//! Keep only definitions selected for this run, even as the project catalog changes.
use crate::{Catalog, Workflow, catalog::execution, embedded::Role, stage::ReviewPolicy};
use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Frozen, reachable definitions. Local edits affect subsequent runs only.
#[derive(Serialize, Deserialize)]
pub(crate) struct Frozen {
    #[serde(default)]
    pub review: ReviewPolicy,
    pub catalog: Catalog,
    pub mode: String,
    pub previous_run: Option<i64>,
    pub templates: Value,
}

impl Frozen {
    pub(crate) fn new(
        mut catalog: Catalog,
        flow: Workflow,
        mode: String,
        previous_run: Option<i64>,
        templates: Value,
    ) -> Result<Self> {
        let mut tasks = flow.tasks().collect::<BTreeSet<_>>();
        let review = ReviewPolicy::ParallelGroups;
        if flow.stages.iter().any(|stage| review.required(stage)) {
            tasks.insert(execution()?.task(Role::LeadReview)?);
        }
        catalog.tasks.retain(|task| tasks.contains(task.id.as_str()));
        let skills: BTreeSet<_> =
            catalog.tasks.iter().flat_map(|task| task.skills.iter()).collect();
        catalog.skills.retain(|skill| skill.preload || skills.contains(&skill.id));
        catalog.workflows = vec![flow];
        catalog.origins.clear();
        Ok(Self { review, catalog, mode, previous_run, templates })
    }

    pub(crate) fn template(&self, id: &str) -> Result<&Value> {
        self.templates
            .as_array()
            .and_then(|list| list.iter().find(|t| t["id"] == id))
            .context("missing frozen template")
    }

    pub(crate) fn flow(&self) -> Result<&Workflow> {
        self.catalog.workflows.first().context("missing frozen workflow")
    }
}
