//! Tool contracts shared by MCP and the tool explorer.
use crate::{Project, Skill, Task, Workflow};
use anyhow::{Context as _, Result};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

/// Typed tool arguments.
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// Start a checklist. Choose `start_new` for empty projects, `start_existing` for adoption, design for features or fixes, refactor for reviews or behavior-preserving changes. Resume existing work with `workflow_status`.
    WorkflowStart {
        /// Workflow ID from `catalog_read`.
        name: String,
        /// Original user request, scope and constraints.
        request: String,
        /// full (default), plan (read only), review (refactor through assessment only).
        mode: Option<String>,
    },
    /// Resume by run number. Returns the request, prior results, blockers, current assignment, delegation guidance and frozen lessons. Omit run for latest.
    WorkflowStatus {
        /// Run number.
        run: Option<i64>,
    },
    /// Update only the current position and receive the next assignment. Never mark unsupported work done. Approval is for the person.
    WorkflowMark {
        /// Run number.
        run: i64,
        /// One-based occurrence returned by status.
        position: usize,
        /// active to claim, blocked to pause, skipped if inapplicable, done after checking evidence.
        status: String,
        /// Evidence, specific blocker or skip reason. Required except for active.
        note: Option<String>,
    },
    /// Write the user-approved arch/arch.spec and lock it at change/specification. Never pass replacement text. Verify coverage before marking done.
    WorkflowApply {
        /// Approved setup run.
        run: i64,
    },
    /// List definitions or read one complete definition before editing. Skill and task IDs include a group, e.g. structure/api.
    CatalogRead {
        /// skill, task or workflow. Omit both fields to list all.
        kind: Option<String>,
        /// Exact ID. Supply kind too.
        id: Option<String>,
    },
    /// Create or replace a complete definition in this project. Use group/name for skills and tasks, name for workflows. Edits apply to future runs.
    CatalogSave {
        /// A Markdown skill, task or ordered workflow.
        item: Definition,
    },
}

/// Definitions are distinguished by their required fields.
#[derive(Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Definition {
    /// Markdown lesson.
    Skill(Skill),
    /// Task assignment.
    Task(Task),
    /// Ordered stages.
    Workflow(Workflow),
}

impl Question {
    /// Execute within a single project.
    ///
    /// # Errors
    /// Invalid input, transition, reference, or storage errors.
    pub fn answer(self, directory: &Path) -> Result<Value> {
        let mut project = Project::open(directory)?;
        Ok(match self {
            Self::WorkflowStart { name, request, mode } => {
                project.start(&name, request, mode.unwrap_or_else(|| "full".into()))?.brief()
            }
            Self::WorkflowStatus { run } => project.status(run)?.brief(),
            Self::WorkflowMark { run, position, status, note } => {
                project.mark((run, position), &status, note.unwrap_or_default(), false)?.brief()
            }
            Self::WorkflowApply { run } => {
                project.apply(run)?;
                json!({"run":run,"locked":true,"next":"Verify coverage with arch_overview and run arch_check before workflow_mark."})
            }
            Self::CatalogRead { kind, id } => {
                project.catalog()?.inspect(kind.as_deref(), id.as_deref())?
            }
            Self::CatalogSave { item } => {
                let (kind, data) = match item {
                    Definition::Skill(s) => ("skill", json!(s)),
                    Definition::Task(t) => ("task", json!(t)),
                    Definition::Workflow(w) => ("workflow", json!(w)),
                };
                let id = data["id"].as_str().context("missing id")?.to_owned();
                project.edit(kind, &id, Some(data))?
            }
        })
    }
}
