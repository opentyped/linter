//! Tool contracts shared by MCP and the tool explorer.
use crate::{Apply, Project, Start};
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

/// Typed tool arguments.
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// Start a workflow the user selected. To present choices, call `catalog_read` with kind workflow and explain each purpose first. Wait for the user's choice. Use plan for a proposal or refactor in review mode for read-only architectural criticism. A run returns its first assignment and guidance. Use `workflow_status` to resume an existing run.
    WorkflowStart(Start),
    /// Resume by run number. Returns the request, `document_id`, prior results, ready positions, current assignment and any parallel assignments. Delegate only the ready positions. Omit run for latest.
    WorkflowStatus {
        /// Positive run number.
        #[schemars(range(min = 1))]
        run: Option<i64>,
    },
    /// Mark a ready position. Completion also writes the run document. Do not resubmit evidence already sent with `docs_append`. Resolve every task before consolidating the stage. Approval is for the person.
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
        })
    }
}
