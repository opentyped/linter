//! A workflow validates every handoff before any stage may start.
use crate::{Context, Kind, Stage, Task, TaskRef, paths::identifier, task::Tasks};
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
    pub(crate) fn occurrences(&self) -> impl Iterator<Item = (&Stage, &crate::Group, &TaskRef)> {
        self.stages.iter().flat_map(|stage| {
            stage
                .groups
                .iter()
                .flat_map(move |group| group.tasks.iter().map(move |task| (stage, group, task)))
        })
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &str> {
        self.occurrences().map(|(_, _, task)| task.id())
    }

    pub(crate) fn independent<'a>(flows: &'a [Self], tasks: Tasks<'_>) -> Option<&'a str> {
        flows.iter().flat_map(Self::occurrences).find_map(|(_, group, task)| {
            (group.context == Context::Blind && tasks.declares(task.id(), "proposal", Kind::Text))
                .then(|| task.id())
        })
    }

    pub(crate) fn validate(
        &self,
        catalog: &[Task],
        defaults: Tasks<'_>,
        independent: Option<&str>,
    ) -> Result<()> {
        identifier("id", &self.id, 1)?;
        ensure!(
            !self.stages.is_empty() && !self.description.trim().is_empty(),
            Error::invalid_argument("a workflow needs a description and stages")
        );
        ensure!(
            self.occurrences()
                .filter(|(_, _, task)| Some(task.id()) == independent)
                .all(|(_, group, _)| group.context == Context::Blind && group.tasks.len() == 1),
            Error::invalid_argument("independent design needs a blind group of its own")
        );
        self.validate_stages(catalog, defaults)?;
        if self.package_review(defaults.0) {
            for id in self.tasks() {
                defaults.check_evidence(Task::find(catalog, id)?)?;
            }
        }
        Ok(())
    }

    fn validate_stages(&self, catalog: &[Task], defaults: Tasks<'_>) -> Result<()> {
        let mut names = BTreeSet::new();
        for (index, stage) in self.stages.iter().enumerate() {
            identifier("stage", &stage.name, 1)?;
            ensure!(
                names.insert(&stage.name),
                Error::invalid_argument(format!("duplicate stage {}", stage.name))
            );
            stage.validate_condition(&self.stages[..index], defaults)?;
            stage
                .validate(catalog, defaults)
                .with_context(|| format!("{} / {}", self.id, stage.name))?;
        }
        Ok(())
    }

    pub(crate) fn produces(&self, catalog: &[Task], name: &str, kind: Kind) -> bool {
        self.tasks().any(|id| Task::find(catalog, id).is_ok_and(|task| task.produces(name, kind)))
    }

    /// A review ends at the first read-only report before the change.
    pub(crate) fn review(&self, catalog: &[Task]) -> Option<&[Stage]> {
        let end = self.stages.iter().take_while(|s| s.read_only(catalog)).position(|s| {
            s.tasks().last().is_some_and(|id| {
                Task::find(catalog, id).is_ok_and(|task| task.produces("report", Kind::Text))
            })
        })?;
        (end + 1 < self.stages.len()).then_some(&self.stages[..=end])
    }

    pub(crate) fn schedule(&self, catalog: &[Task], mode: &str) -> Result<Self> {
        let stages = match mode {
            "full" => self.stages.clone(),
            "review" => self
                .review(catalog)
                .context(
                    Error::invalid_argument("review needs a read-only report before the change")
                        .at("mode"),
                )?
                .to_vec(),
            "plan" => self.plan(catalog),
            _ => bail!(Error::invalid_argument("choose full, plan or review").at("mode")),
        };
        ensure!(
            !stages.is_empty(),
            Error::failed_precondition("this workflow has no read-only planning stage")
        );
        Ok(Self { id: self.id.clone(), description: self.description.clone(), stages })
    }

    fn plan(&self, catalog: &[Task]) -> Vec<Stage> {
        let packages = self.package_review(catalog);
        let mut plan = Vec::new();
        for stage in &self.stages {
            if stage.read_only(catalog) {
                plan.push(stage.clone());
            } else if !(packages && stage.annotations_only(catalog)) {
                break;
            }
        }
        plan
    }

    pub(crate) fn package_review(&self, catalog: &[Task]) -> bool {
        self.produces(catalog, "inventory", Kind::Data)
            && self.produces(catalog, "ledger", Kind::Data)
            && self.produces(catalog, "proposals", Kind::Data)
    }
}
