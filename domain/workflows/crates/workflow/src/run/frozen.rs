//! Keep only definitions selected for this run, even as the project catalog changes.
use crate::{Catalog, Workflow, stage::ReviewPolicy};
use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Frozen, reachable definitions. Local edits affect subsequent runs only.
#[derive(Serialize, Deserialize)]
pub(crate) struct Frozen {
    #[serde(default)]
    pub review: ReviewPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lead: Option<String>,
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
        let lead = if flow.stages.iter().any(|stage| review.required(stage)) {
            let id = crate::Library::released()?.lead()?;
            tasks.insert(id);
            Some(id.to_owned())
        } else {
            None
        };
        catalog.tasks.retain(|task| tasks.contains(task.id.as_str()));
        let skills: BTreeSet<_> =
            catalog.tasks.iter().flat_map(|task| task.skills.iter()).collect();
        catalog.skills.retain(|skill| skill.preload || skills.contains(&skill.id));
        catalog.workflows = vec![flow];
        catalog.origins.clear();
        Ok(Self { review, lead, catalog, mode, previous_run, templates })
    }

    /// Older runs retained the definition but did not store the ID separately.
    pub(crate) fn lead(&self) -> Result<&str> {
        if let Some(id) = self.lead.as_deref() {
            return Ok(id);
        }
        // The implicit review is the only frozen task missing from the explicit groups.
        let assigned = self.flow()?.tasks().collect::<BTreeSet<_>>();
        let mut implicit = self.catalog.tasks.iter().filter(|t| !assigned.contains(t.id.as_str()));
        let lead = implicit.next().context("missing frozen lead review task")?;
        anyhow::ensure!(implicit.next().is_none(), "ambiguous frozen lead review task");
        Ok(&lead.id)
    }

    pub(crate) fn package_review(&self) -> Result<bool> {
        Ok(self.flow()?.package_review(crate::Library::released()?.0))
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
