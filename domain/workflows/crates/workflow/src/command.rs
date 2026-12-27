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
    /// full (default), plan (read only), review (refactor through assessment only).
    mode: Option<String>,
}

/// Install the approved proposal of a setup run.
#[derive(Clone, Copy, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schemars(description = "")]
pub struct Apply {
    /// Approved setup run.
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    run: i64,
}

impl Start {
    /// Start a full run unless the caller selects a mode.
    ///
    /// # Errors
    /// Preserves the error from [`Project::start`] for invalid input, a missing workflow
    /// or a storage failure.
    pub fn execute(self, project: &mut Project) -> Result<Run> {
        project.start(&self.name, self.request, self.mode.unwrap_or_else(|| "full".into()))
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
