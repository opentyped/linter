//! Projecting relationships and simulating flows are read-only operations.
use crate::{CodeReference, MAIN, Note, invalid, project::Design};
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

/// The full design for the local UI. Agent clients can page through a selected neighborhood.
#[derive(Debug, Serialize, ToSchema)]
pub struct KnowledgeView {
    /// Revision shared by the graph and its flows.
    pub revision: String,
    /// Concrete relationships, open questions and flow definitions.
    pub graph: Graph,
    /// Lexical grouping of the concrete claims.
    pub projection: Projection,
    /// Unique concept IDs with definitions and ancestry.
    pub concepts: BTreeMap<String, Concept>,
    /// Each assertion ID maps to three concrete concept IDs.
    pub terms: BTreeMap<String, [String; 3]>,
    /// Assertion IDs with a missing or changed document.
    pub stale: Vec<String>,
    /// Procedures whose order or decisions need source review.
    pub stale_flows: Vec<String>,
    /// File and declaration links, including current status.
    pub references: Vec<CodeReference>,
    /// Discussion on concrete concepts, assertions and flow steps.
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
        let (design, revision) = Design::read(root, graph, version)?;
        let concepts = design.validate()?;
        ensure!(
            pins.keys().all(|id| concepts.contains_key(id)),
            Error::invalid_argument("pin a concrete concept ID")
        );
        let projection = Projection::new(&design.graph, &concepts, depth, pins).map_err(invalid)?;
        let stale = design.stale(root)?;
        let stale_flows = design.stale_flows(root)?;
        let references = CodeReference::inspect(root, design.references)?;
        let graph = design.graph;
        let terms = graph.assertions.iter().map(|(id, a)| (id.clone(), a.terms())).collect();
        Ok(Self {
            revision,
            graph,
            projection,
            concepts,
            terms,
            stale,
            stale_flows,
            references,
            notes: design.notes,
        })
    }
}

/// Provide a saved scenario name or a complete set of integer inputs.
#[derive(Debug, Deserialize, ToSchema, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Simulation {
    /// Graph containing the flow. Defaults to main.
    pub graph: Option<String>,
    /// Named read-only snapshot. Omit for the working graph.
    pub version: Option<String>,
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
    /// Missing flow or inputs, obsolete evidence, disputed step, arithmetic or traversal failure.
    pub fn run(&self, root: &Path, name: &str) -> Result<Trace> {
        let (design, revision) =
            Design::read(root, self.graph.as_deref().unwrap_or(MAIN), self.version.as_deref())?;
        if let Some(expected) = &self.revision {
            crate::project::check_revision(expected, &revision)?;
        }
        design.validate()?;
        let procedure = design.flow(name)?;
        design.ready(root, procedure)?;
        let flow = &procedure.definition;
        flow.run(self.arguments(flow)?).map_err(invalid).map_err(Into::into)
    }
}
