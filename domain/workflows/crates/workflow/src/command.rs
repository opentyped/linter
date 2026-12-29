//! Requests shared by the run endpoints and workflow tools.
use crate::{Project, Run};
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;

/// Start a workflow from the current catalog.
#[derive(Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schemars(description = "")]
pub struct Start {
    /// The workflow’s `id` from `catalog_read`.
    name: String,
    /// Original user request, scope and constraints.
    request: String,
    /// full (default), plan (read only), review (refactor through assessment only). A revision keeps its prior mode.
    mode: Option<String>,
    /// For changed requirements, link a complete or blocked run. Begin with a fresh request.
    /// No decisions, approvals or notes are copied. The blocked run becomes read-only.
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    previous_run: Option<i64>,
}

/// Install the approved proposal of a setup run.
#[derive(Clone, Copy, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schemars(description = "")]
pub struct Apply {
    /// Approved setup run.
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub run: i64,
}

impl Start {
    /// Start a workflow. Revised work inherits its previous mode.
    ///
    /// # Errors
    /// Preserves the error from [`Project::start`] for invalid input, a missing workflow
    /// or a storage failure.
    pub fn execute(self, project: &mut Project) -> Result<Run> {
        project.start_after(&self.name, self.request, self.mode, self.previous_run)
    }
}

impl Apply {
    /// Return the run number after installation succeeds.
    ///
    /// # Errors
    /// Preserves the error from [`Project::apply`] for missing approval, conflicting
    /// edits or an installation failure.
    pub fn execute(self, project: &Project) -> Result<i64> {
        project.apply(self.run)?;
        Ok(self.run)
    }
}
