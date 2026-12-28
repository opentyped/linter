//! Tool contracts shared by MCP and the tool explorer.
use crate::{Apply, Definition, Project, Start};
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

/// Typed tool arguments.
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// Start a checklist. Choose `start_new` or `start_existing` for setup, `design` for features or fixes, `refactor` for behavior-preserving changes, `packages` for shared code or `docs` to audit and trim documents. Use `plan` for a read-only proposal. Start a separate `full` run to apply it.
    WorkflowStart(Start),
    /// Resume by run number. Returns the request, prior results, blockers, current assignment, delegation guidance and frozen lessons. Omit run for latest.
    WorkflowStatus {
        /// Positive run number.
        #[schemars(range(min = 1))]
        run: Option<i64>,
    },
    /// Update only the current position and receive the next assignment. Never mark unsupported work done. Approval is for the person.
    WorkflowMark {
        /// Positive run number.
        #[schemars(range(min = 1))]
        run: i64,
        /// One-based occurrence returned by status.
        position: usize,
        /// active to claim, blocked to pause, skipped if inapplicable, done after checking evidence.
        #[schemars(with = "crate::Progress")]
        status: String,
        /// Evidence, specific blocker or skip reason from this run. Required except for active. Copying the worked example is rejected.
        note: Option<String>,
    },
    /// Write the user-approved stopslop/stopslop.spec and lock it at change/specification. Never pass replacement text. Verify coverage before marking done.
    WorkflowApply(Apply),
    /// List definitions or read one complete definition before editing. Skill and task IDs include a group, e.g. structure/api.
    CatalogRead {
        /// skill, task or workflow. Omit both fields to list all.
        kind: Option<String>,
        /// Exact ID. Supply kind too.
        id: Option<String>,
    },
    /// Create or replace a complete definition. Use group/name for skills and tasks, name for workflows. Each task needs three worked example lines starting with `- **Input**`, `- **Action**`, `- **Result**` in order. Edits apply to future runs.
    CatalogSave {
        /// The complete skill, task or workflow object returned by `catalog_read`, without a kind wrapper.
        item: Definition,
    },
}

impl Question {
    /// Execute within a single project.
    ///
    /// # Errors
    /// Invalid input, transition, reference, or storage errors.
    pub fn answer(self, directory: &Path) -> Result<Value> {
        let mut project = Project::open(directory)?;
        Ok(match self {
            Self::WorkflowStart(start) => start.execute(&mut project)?.brief(),
            Self::WorkflowStatus { run } => project.status(run)?.brief(),
            Self::WorkflowMark { run, position, status, note } => project
                .mark((run, position), crate::Update::Mark(&status), note.unwrap_or_default())?
                .brief(),
            Self::WorkflowApply(apply) => {
                let run = apply.execute(&project)?;
                json!({"run":run,"locked":true,"next":"Verify coverage with arch_overview and run arch_check before workflow_mark."})
            }
            Self::CatalogRead { kind, id } => {
                project.catalog()?.inspect(kind.as_deref(), id.as_deref())?
            }
            Self::CatalogSave { item } => {
                project.save(&item)?;
                serde_json::to_value(item)?
            }
        })
    }
}
