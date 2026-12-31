//! Projecting relationships and simulating flows are read-only operations.
use crate::{
    CodeReference, Note,
    catalog::Catalog,
    flows::{self, FlowLink, FlowSummary, Process},
    invalid,
    project::Design,
    sources::Sources,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::{
    Concept, Graph, Projection,
    flow::{Flow, State, Trace},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};
use utoipa::ToSchema;

#[derive(Default, Deserialize, JsonSchema)]
pub(super) struct Window {
    /// Resume at this offset in unchanged results.
    #[serde(default)]
    pub(super) offset: usize,
    /// Maximum results to return, default 12.
    #[schemars(range(min = 1, max = 50))]
    limit: Option<usize>,
}

impl Window {
    pub(super) fn limit(&self) -> Result<usize> {
        let limit = self.limit.unwrap_or(12);
        ensure!((1..=50).contains(&limit), Error::invalid_argument("limit must be 1 to 50"));
        Ok(limit)
    }

    pub(super) fn next(&self, returned: usize, total: usize) -> Option<usize> {
        let end = self.offset.saturating_add(returned);
        (end < total).then_some(end)
    }
}

pub(super) fn with_revision(
    graph: &str,
    version: Option<&str>,
    revision: String,
    mut result: Value,
) -> Value {
    result["graph_name"] = graph.into();
    result["version"] = json!(version);
    result["revision"] = revision.into();
    result
}

/// Titles and evidence checks from the same reading of each cited document.
#[derive(Debug, Serialize, ToSchema)]
pub struct DocumentReview {
    /// Current document titles for navigating by source. A missing document keeps its ID.
    pub document_titles: BTreeMap<String, String>,
    /// Assertion IDs with a missing or changed document.
    pub stale: Vec<String>,
}

/// Concrete noun identities and the lexical evidence for the types in each domain.
#[derive(Debug, Serialize, ToSchema)]
pub struct EntityIndex {
    /// Available vocabularies and their revisions.
    #[serde(flatten)]
    pub(super) catalog: Catalog,
    /// Local entity names mapped to their concrete noun IDs for links and notes.
    pub entity_ids: BTreeMap<String, String>,
    /// Unique concept IDs with definitions and ancestry.
    pub concepts: BTreeMap<String, Concept>,
    /// Each assertion ID maps to three concrete concept IDs.
    pub terms: BTreeMap<String, [String; 3]>,
    /// Chosen type senses with their definitions and parent paths.
    pub type_meanings: BTreeMap<String, Concept>,
}

impl EntityIndex {
    fn new(
        root: &Path,
        graph: &Graph,
        frozen: Option<ontology::Ontology>,
        concepts: BTreeMap<String, Concept>,
    ) -> Result<Self> {
        let terms = graph.assertions.iter().map(|(id, a)| (id.clone(), a.terms())).collect();
        let entity_ids = graph.terms();
        let mut catalog = Catalog::read(root)?;
        if let Some(schema) = frozen {
            catalog.ontologies.insert(graph.ontology.clone(), schema);
        }
        let mut type_meanings = BTreeMap::new();
        for schema in catalog.ontologies.values() {
            type_meanings.extend(schema.meanings()?);
        }
        Ok(Self { catalog, entity_ids, concepts, terms, type_meanings })
    }
}

/// The full design for the local UI. Agent clients can page through a selected neighborhood.
#[derive(Debug, Serialize, ToSchema)]
pub struct KnowledgeView {
    /// Revision of the selected graph.
    pub revision: String,
    /// Concrete entities, relationships and open questions.
    pub graph: Graph,
    /// Bind each local entity to its inspectable noun and type.
    #[serde(flatten)]
    pub entities: EntityIndex,
    /// Lexical grouping of the concrete claims.
    pub projection: Projection,
    /// Source documents and relationships needing review.
    #[serde(flatten)]
    pub documents: DocumentReview,
    /// File and declaration links, including current status.
    pub references: Vec<CodeReference>,
    /// Independent processes available for navigation.
    pub flows: Vec<FlowSummary>,
    /// Step references to this working graph's entities.
    pub flow_links: Vec<FlowLink>,
    /// Discussion on concrete concepts and assertions.
    pub notes: Vec<Note>,
}

impl KnowledgeView {
    /// Review the saved design at a lexical depth, optionally pinning particular terms.
    ///
    /// # Errors
    /// Invalid stored relationships, unusable vocabulary, unknown pins or unreadable files.
    pub fn read(
        root: &Path,
        graph: &str,
        version: Option<&str>,
        depth: Option<usize>,
        pins: &BTreeMap<String, usize>,
    ) -> Result<Self> {
        let (design, revision, concepts) = if graph.is_empty() && version.is_none() {
            (Design::default(), String::new(), BTreeMap::new())
        } else {
            let (design, revision) = Design::read(root, graph, version)?;
            let concepts = design.validate(root)?;
            (design, revision, concepts)
        };
        let (flows, flow_links) = flows::list_all(root, version.is_none().then_some(graph))?;
        ensure!(
            pins.keys().all(|id| concepts.contains_key(id)),
            Error::invalid_argument("pin a concrete concept ID")
        );
        let projection = Projection::new(&design.graph, &concepts, depth, pins).map_err(invalid)?;
        let mut sources = Sources::new(root);
        let stale = design.stale(&mut sources)?;
        let references = CodeReference::inspect(root, design.references)?;
        let graph = design.graph;
        Ok(Self {
            entities: EntityIndex::new(root, &graph, design.frozen, concepts)?,
            flows,
            flow_links,
            revision,
            graph,
            projection,
            documents: DocumentReview { stale, document_titles: sources.titles() },
            references,
            notes: design.notes,
        })
    }
}

/// Provide a saved scenario name or a complete set of integer inputs.
#[derive(Debug, Deserialize, ToSchema, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Simulation {
    /// Simulate only the revision shown in the viewer or returned by `flows_read`.
    pub revision: Option<String>,
    /// Name from the selected flow.
    pub scenario: Option<String>,
    /// Values for every read-only input slot.
    #[schema(value_type = Option<BTreeMap<String, i64>>)]
    pub inputs: Option<State>,
}

impl Simulation {
    fn arguments<'a>(&'a self, flow: &'a Flow) -> Result<&'a State> {
        match (&self.scenario, &self.inputs) {
            (Some(id), None) => flow
                .scenarios
                .get(id)
                .with_context(|| Error::not_found(format!("unknown scenario {id}"))),
            (None, Some(values)) => Ok(values),
            _ => Err(Error::invalid_argument("supply one scenario name or one input map").into()),
        }
    }

    /// Run the selected flow in memory. Never invoke project code or handlers.
    ///
    /// # Errors
    /// Missing flow or inputs, obsolete evidence, missing node, arithmetic or traversal failure.
    pub fn run(&self, root: &Path, name: &str) -> Result<Trace> {
        let (procedure, revision) = Process::read(root, name)?;
        if let Some(expected) = &self.revision {
            crate::files::check_revision(expected, &revision)?;
        }
        procedure.ready(root, name)?;
        let flow = &procedure.definition;
        flow.run(self.arguments(flow)?).map_err(invalid).map_err(Into::into)
    }
}
