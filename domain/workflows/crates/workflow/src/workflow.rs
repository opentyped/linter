//! A workflow validates every handoff before any stage may start.
use crate::{Stage, Task, builtin, design, paths::identifier};
use anyhow::{Context as _, Result, bail, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Ordered stage definitions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// Short name for starting a run.
    pub id: String,
    /// When to choose this workflow.
    pub description: String,
    /// Each stage receives the previous stage's approved result.
    pub stages: Vec<Stage>,
}

impl Workflow {
    pub(crate) fn validate(&self, catalog: &[Task]) -> Result<()> {
        identifier("id", &self.id, 1)?;
        ensure!(
            !self.stages.is_empty() && !self.description.trim().is_empty(),
            Error::invalid_argument("a workflow needs a description and stages")
        );
        self.validate_stages(catalog)?;
        design::validate(&self.id, &self.stages, catalog)?;
        if self.id == design::REFACTOR {
            design::require_review(self.review()?, catalog)?;
        }
        Ok(())
    }

    fn validate_stages(&self, catalog: &[Task]) -> Result<()> {
        let mut names = BTreeSet::new();
        for (index, stage) in self.stages.iter().enumerate() {
            identifier("stage", &stage.name, 1)?;
            ensure!(
                names.insert(&stage.name),
                Error::invalid_argument(format!("duplicate stage {}", stage.name))
            );
            stage.validate_condition(&self.stages[..index])?;
            stage.validate(catalog).with_context(|| format!("{} / {}", self.id, stage.name))?;
        }
        Ok(())
    }

    fn review(&self) -> Result<&[Stage]> {
        self.stages
            .iter()
            .position(|stage| stage.name == builtin::ASSESSMENT)
            .map(|end| &self.stages[..=end])
            .with_context(|| Error::failed_precondition("review needs an assessment stage"))
    }

    fn plan(&self, catalog: &[Task]) -> Vec<Stage> {
        let stages = self.stages.iter();
        let read_only = |stage: &&Stage| stage.read_only(catalog);
        if self.id == builtin::PACKAGES {
            // The package report can cite source ranges without the annotation stage.
            stages.filter(read_only).cloned().collect()
        } else {
            stages.take_while(read_only).cloned().collect()
        }
    }

    pub(crate) fn schedule(&self, catalog: &[Task], mode: &str) -> Result<Self> {
        let stages = match mode {
            "full" => self.stages.clone(),
            "review" if self.id == design::REFACTOR => self.review()?.to_vec(),
            "plan" => self.plan(catalog),
            _ => bail!(
                Error::invalid_argument("choose full, plan, or review for refactor").at("mode")
            ),
        };
        ensure!(
            !stages.is_empty(),
            Error::failed_precondition("this workflow has no read-only planning stage")
        );
        Ok(Self { id: self.id.clone(), description: self.description.clone(), stages })
    }
}
