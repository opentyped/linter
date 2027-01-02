//! A coordinator owns the single snapshot and handoff a later stage can consume.
use crate::{
    Artifact, Project, Run, StageState, Task, integration::Integration, run::Evidence,
    submission::publish, verify::Attempt,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::json;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Accept the integrated snapshot after checking every group.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Consolidate {
    /// Claimed coordinator assignment.
    pub assignment: String,
    /// One review per group name, including rejected alternatives.
    pub reviews: BTreeMap<String, String>,
    /// Input to the next stage.
    pub handoff: Handoff,
}

/// Handoff written by the stage coordinator.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    /// Decision and rationale.
    pub decision: String,
    /// What was done and verified.
    pub action: String,
    /// Next owner and input, or final outcome.
    pub next: String,
}

impl Consolidate {
    /// Check every contribution and publish one verified input for the next stage.
    ///
    /// # Errors
    /// Review is incomplete, a conflict remains, or integration invalidates a deliverable.
    pub fn execute(&self, project: &Project) -> Result<Run> {
        let (run, frozen) = project.locate(&self.assignment)?;
        let attempt = Attempt::new(project, &run, &frozen, &self.assignment)?;
        ensure!(
            attempt.item.coordinator() && attempt.item.status == "active",
            Error::failed_precondition(
                "claim the coordinator and resolve conflicts before consolidation"
            )
        );
        let _checkout = attempt.exclusive()?;
        publish(&attempt, self.integrate(&attempt))
    }

    fn integrate(&self, attempt: &Attempt<'_>) -> Result<Evidence> {
        self.validate(attempt.stage)?;
        let mut result = attempt.propose()?;
        result.artifacts = self.artifacts(attempt)?;
        let integration = Integration::new(attempt, &result.snapshot)?;
        let checks = integration.recheck()?;
        result.artifacts.extend(integration.patch()?);
        let passed = attempt.checks(&result.snapshot, &checks, None)?;
        result.verification = json!({
            "groups":self.reviews.keys().collect::<Vec<_>>(),
            "selected":attempt.item.checkpoint.selected,
            "checks":passed
        });
        Ok(result)
    }

    fn validate(&self, stage: &StageState) -> Result<()> {
        ensure!(
            self.reviews.len() + 1 == stage.assignments.len(),
            Error::invalid_argument("review every group by name")
        );
        for item in stage.assignments.iter().filter(|a| !a.coordinator()) {
            let review = self.reviews.get(&item.name);
            ensure!(
                item.status == "complete" && review.is_some_and(|s| !s.trim().is_empty()),
                Error::invalid_argument(format!("review group {}", item.name))
            );
        }
        self.handoff.validate()
    }

    fn artifacts(&self, attempt: &Attempt<'_>) -> Result<Vec<Artifact>> {
        let root = &attempt.project.root;
        let handoff = serde_json::to_value(&self.handoff)?;
        let task = Task::find(&attempt.frozen.catalog.tasks, &attempt.item.pending()?.task)?;
        let contract = task.outputs.get("handoff").context("missing handoff contract")?;
        contract.validate_value("handoff", &handoff)?;
        let reviews = serde_json::to_value(&self.reviews)?;
        Ok(vec![
            Artifact::store_json(root, "handoff", "data", &handoff)?,
            Artifact::store_json(root, "reviews", "data", &reviews)?,
        ])
    }
}

impl Handoff {
    fn validate(&self) -> Result<()> {
        ensure!(
            [&self.decision, &self.action, &self.next].iter().all(|s| !s.trim().is_empty()),
            Error::invalid_argument("provide a decision, action and next step")
        );
        Ok(())
    }
}
