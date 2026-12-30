//! Graph selection is explicit on each call, independent of other agents and open tabs.
use crate::{
    activity::Target,
    scope::{self, Scope},
};
use anyhow::{Result, ensure};
use error::Error;
use knowledge::{
    Author, Browse, Edit, FlowEdit, GraphRequest, KnowledgeEdit, LinkEdit, MAIN, NoteEdit,
    Simulation, Term,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) enum Design {
    /// List project graphs and their named, read-only revisions. Pass graph and optionally version to read a specific design. The default working graph is main.
    #[serde(rename = "knowledge_graphs")]
    #[expect(
        clippy::empty_enum_variants_with_brackets,
        reason = "MCP tools take an object even when there are no arguments"
    )]
    Graphs {},
    /// Read discussion on concrete concepts, relationships and flow steps. Use author="user" to locate feedback. Follow next as offset for more notes, including when a graph or flow says `notes_truncated`.
    #[serde(rename = "knowledge_notes")]
    Notes(knowledge::NoteQuery),
    /// Create or copy a graph by name, use `save_revision` for compressed YAML, or restore after user confirmation. For restore, read both the saved version (`revision`) and the working graph (`head_revision`).
    #[serde(rename = "knowledge_manage")]
    Manage(GraphRequest),
    /// Reply on a concept, assertion or flow step. Supply target and text to add, id and text to edit, or id and delete to remove your own note. Returns `note_id` and the new revision. Notes never establish requirements.
    #[serde(rename = "knowledge_note")]
    Note(NoteEdit),
    /// Read the software design. Use summary=true for a compact inventory or document="goal" for claims from the Goal. Follow an ID with focus for its evidence, rules and flow uses. Search by path and declaration from code. Page with next as offset. Depth changes the view only.
    #[serde(rename = "knowledge_read")]
    Read(Browse),
    /// Look up noun and verb meanings before adding relationships. Choose a sense or leave it unresolved. Repeat with a sense ID to inspect all ancestors. A broader noun match is optional and only allowed for a sourced claim.
    #[serde(rename = "knowledge_senses")]
    Senses {
        /// Nouns and verbs from the current design conversation.
        #[schemars(length(min = 1, max = 24))]
        terms: Vec<Term>,
    },
    /// Expand the graph with exact source quotes or explicit proposals. To review a changed citation, replace the individual evidence index at this revision. Return competing interpretations to the user before resolving them. Read back the returned IDs before modeling flows.
    #[serde(rename = "knowledge_save")]
    Save(KnowledgeEdit),
    /// Bind an individual concept, assertion or flow step to an existing file or declaration. Use the graph revision. Remove stale links by ID or refresh reviewed code. A link does not establish a requirement.
    #[serde(rename = "knowledge_link")]
    Link(LinkEdit),
    /// Test sourced rules against observed values, independently of lexical depth and procedure order. Missing inputs can produce unknown. No project code runs.
    #[serde(rename = "knowledge_evaluate")]
    Evaluate {
        /// Graph name. Defaults to main.
        graph: Option<String>,
        /// Named revision. Omit for the working graph.
        version: Option<String>,
        /// Observed values. Limit claims with scope, e.g.
        /// `{"scope":{"predicate":"delete","object":"ticket"},"other_owner":true}`.
        /// The action field only checks before timing. Use `{"events":{"call":true}}`
        /// for triggers and after, `{"value":"5000.01","unit":"USD"}` for a measurement.
        scenario: serde_json::Map<String, Value>,
    },
    /// List application flows, pass name for steps, branches and examples, or pass assertion to find every flow and step that reuses it. These describe product behavior, separate from automation workflows.
    #[serde(rename = "flows_read")]
    Flows {
        /// Graph name. Defaults to main.
        graph: Option<String>,
        /// Named revision. Omit for the working graph.
        version: Option<String>,
        /// Return the full definition of this flow.
        name: Option<String>,
        /// Alternatively, list all uses of this assertion ID.
        assertion: Option<String>,
    },
    /// Save a flow with a quote establishing the order and branches. Reference positive, unconditional sourced assertion IDs. Each step sets integer slots simultaneously, then chooses next, branch or end. Use space-separated expressions such as 'left - 1' or 'left > 0'. Scenarios declare inputs. No code runs.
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
    pub(super) fn answer(self, scope: &Scope<'_>, target: &mut Target) -> Result<String> {
        let write = matches!(
            self,
            Self::Save(_) | Self::Link(_) | Self::Procedure(_) | Self::Note(_) | Self::Manage(_)
        );
        let (root, run) = scope.notes(write)?;
        if write {
            target.run = scope::write_run(&root, run)?;
        }
        let answer = match self {
            Self::Graphs {} => json!({"graphs": knowledge::list(&root)?}),
            Self::Notes(query) => query.read(&root)?,
            Self::Manage(request) => json!(request.apply(&root, target.run.is_some())?),
            Self::Note(edit) => json!(Edit::Note(Author::Agent, edit).save(&root)?),
            Self::Read(query) => query.read(&root)?,
            Self::Senses { terms } => knowledge::meanings(&terms)?,
            Self::Evaluate { graph, version, scenario } => knowledge::evaluate(
                &root,
                graph.as_deref().unwrap_or(MAIN),
                version.as_deref(),
                &Value::Object(scenario),
            )?,
            Self::Save(edit) => json!(Edit::Graph(edit).save(&root)?),
            Self::Link(edit) => json!(Edit::Links(edit).save(&root)?),
            Self::Flows { graph, version, name, assertion } => knowledge::procedures(
                &root,
                graph.as_deref().unwrap_or(MAIN),
                version.as_deref(),
                name.as_deref(),
                assertion.as_deref(),
            )?,
            Self::Procedure(edit) => json!(Edit::Flow(edit).save(&root)?),
            Self::Run { name, simulation, offset } => {
                let trace = simulation.run(&root, &name)?;
                trace_page(&trace, offset)?
            }
        };
        Ok(serde_json::to_string(&answer)?)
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
