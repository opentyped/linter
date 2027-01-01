//! Graph selection is explicit on each call, independent of other agents and open tabs.
use crate::{
    activity::Target,
    scope::{self, Scope},
};
use anyhow::{Result, ensure};
use error::Error;
use knowledge::{
    Author, Browse, Edit, FlowEdit, FlowQuery, GraphRequest, KnowledgeEdit, LinkEdit, NoteEdit,
    OntologyEdit, OntologyQuery, Simulation, Term,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) enum Design {
    /// List project graphs and their named revisions. Use `knowledge_read` with graph and optionally version to read one.
    #[serde(rename = "knowledge_graphs")]
    #[expect(
        clippy::empty_enum_variants_with_brackets,
        reason = "MCP tools take an object even when there are no arguments"
    )]
    Graphs {},
    /// Start here. List project and built-in ontologies or pass ontology to inspect its purpose, construction guidance, entity types, properties, directed relations, graphs and flows.
    #[serde(rename = "ontology_read")]
    Ontologies(OntologyQuery),
    /// Define a reusable vocabulary independently of graphs. Supply a complete definition with description, construction guidance, types and allowed relations. Existing graphs must still fit. Removing a local override restores the built-in.
    #[serde(rename = "ontology_save")]
    Define(OntologyEdit),
    /// Read discussion on concrete concepts, relationships and flow steps. Use author="user" to locate feedback. Use the continuation offset to read more notes.
    #[serde(rename = "knowledge_notes")]
    Notes(knowledge::NoteQuery),
    /// Create a graph with name, purpose and ontology. Copy a graph without its flows, use `save_revision` for compressed YAML, or restore after user confirmation. For restore, read both the saved version (`revision`) and the working graph (`head_revision`).
    #[serde(rename = "knowledge_manage")]
    Manage(GraphRequest),
    /// Reply on a concept, assertion or flow step. Supply target and text to add, id and text to edit, or id and delete to remove your own note. Returns the note ID and new revision. Notes never establish requirements.
    #[serde(rename = "knowledge_note")]
    Note(NoteEdit),
    /// Explore a named graph. Call `knowledge_graphs` first for available names. Pass graph with summary=true and overview=true or query a term. Set focus to an entity name or ID for direct relationships. Omit summary for evidence, code and flow steps. Use overview=true without summary or offset for the complete container map. Follow the continuation offset for more matches.
    #[serde(rename = "knowledge_read")]
    Read(Browse),
    /// Look up nouns or verbs before choosing types. Repeat with selected sense IDs to inspect `WordNet` ancestry and shared parents. Leave an unsuitable meaning unresolved. Only sourced claims can use a broader noun match.
    #[serde(rename = "knowledge_senses")]
    Senses {
        /// Nouns and verbs from the current design conversation.
        #[schemars(length(min = 1, max = 24))]
        terms: Vec<Term>,
    },
    /// Save connected entities and relationships in a named graph. Use containers to replace all groups of entities by name. Follow its ontology for types, required properties and allowed relations. Cite exact text or mark a proposal. Ask before resolving conflicts.
    #[serde(rename = "knowledge_save")]
    Save(KnowledgeEdit),
    /// Bind an individual concept, assertion or flow step to a file, declaration or exact lines. For SQL, use location `{path, line, end_line}` starting on a unique line. Supply graph or flow and its own revision. Remove stale links by ID or refresh reviewed code. A link does not establish a requirement.
    #[serde(rename = "knowledge_link")]
    Link(LinkEdit),
    /// Test sourced rules against observed values, independently of lexical depth and procedure order. Missing inputs can produce unknown. No project code runs.
    #[serde(rename = "knowledge_evaluate")]
    Evaluate {
        /// Name of the selected graph.
        graph: String,
        /// Named revision. Omit for the working graph.
        version: Option<String>,
        /// Observed values. Limit claims with scope, e.g.
        /// `{"scope":{"predicate":"delete","object":"ticket"},"other_owner":true}`.
        /// The action field only checks before timing. Use `{"events":{"call":true}}`
        /// for triggers and after, `{"value":"5000.01","unit":"USD"}` for a measurement.
        scenario: serde_json::Map<String, Value>,
    },
    /// List independent application flows, select a name for steps and scenarios, or filter by graph and optionally entity to find uses of a node.
    #[serde(rename = "flows_read")]
    Flows(FlowQuery),
    /// Save a separate process with its own revision ("new" first). Each step uses node {graph,entity}. Cite the passage establishing order and branches. Steps update integer slots, then choose next, branch or end. Scenarios declare inputs.
    #[serde(rename = "flows_save")]
    Procedure(FlowEdit),
    /// Simulate one application flow in memory. Inspect the state and branch at every visit. Supply a scenario name or all input values. This does not execute the implementation.
    #[serde(rename = "flows_run")]
    Run {
        /// Flow name from `flows_read`.
        name: String,
        #[serde(flatten)]
        simulation: Simulation,
        /// Resume the same trace at this zero-based visit.
        #[serde(default)]
        offset: usize,
    },
}

impl Design {
    pub(super) fn answer(self, scope: &Scope<'_>, target: &mut Target) -> Result<Value> {
        let write = matches!(
            self,
            Self::Define(_)
                | Self::Save(_)
                | Self::Link(_)
                | Self::Procedure(_)
                | Self::Note(_)
                | Self::Manage(_)
        );
        let (root, run) = scope.notes(write)?;
        if write {
            target.run = scope::write_run(&root, run)?;
        }
        let answer = match self {
            Self::Graphs {} => json!({"graphs": knowledge::list(&root)?}),
            Self::Ontologies(query) => query.read(&root)?,
            Self::Define(edit) => json!(edit.save(&root)?),
            Self::Notes(query) => query.read(&root)?,
            Self::Manage(request) => json!(request.apply(&root, target.run.is_some())?),
            Self::Note(edit) => json!(Edit::Note(Author::Agent, edit).save(&root)?),
            Self::Read(query) => query.read(&root)?,
            Self::Senses { terms } => knowledge::meanings(&terms)?,
            Self::Evaluate { graph, version, scenario } => {
                knowledge::evaluate(&root, &graph, version.as_deref(), &Value::Object(scenario))?
            }
            Self::Save(edit) => json!(Edit::Graph(edit).save(&root)?),
            Self::Link(edit) => json!(Edit::Links(edit).save(&root)?),
            Self::Flows(query) => json!(query.read(&root)?),
            Self::Procedure(edit) => json!(edit.save(&root)?),
            Self::Run { name, simulation, offset } => {
                let trace = simulation.run(&root, &name)?;
                trace_page(&trace, offset)?
            }
        };
        Ok(answer)
    }
}

fn trace_page(trace: &knowledge::Trace, offset: usize) -> Result<Value> {
    let count = trace.frames.len();
    ensure!(offset < count, Error::invalid_argument("offset is outside the simulated trace"));
    let mut budget = crate::tool::MOST_BYTES - 512;
    let mut end = offset;
    for frame in &trace.frames[offset..] {
        let bytes = serde_json::to_vec(frame)?.len() + 1;
        if end > offset && bytes > budget {
            break;
        }
        budget = budget.saturating_sub(bytes);
        end += 1;
    }
    Ok(json!({"outcome":trace.outcome,"visits":count,"offset":offset,
        "frames":&trace.frames[offset..end],"next":(end<count).then_some(end)}))
}
