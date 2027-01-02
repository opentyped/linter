//! Capture the request, Git baseline and reachable definitions exactly once.
use crate::{Project, Run, run::Frozen};
use anyhow::{Result, ensure};
use error::Error;
use store::resources::random_id;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Begin execution of a workflow the user selected.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// Workflow ID.
    pub name: String,
    /// Original request and constraints.
    #[serde(default)]
    pub request: String,
    /// full (default), plan for read-only planning, or review for the refactor assessment.
    pub mode: Option<String>,
    /// Restart with new requirements. No decisions or approvals are inherited.
    pub previous_run: Option<i64>,
}

/// Apply the final reviewed result to the original checkout, without staging.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Apply {
    /// Completed run.
    pub run: i64,
    /// Final Git snapshot the user reviewed.
    pub snapshot: String,
}

impl Start {
    /// Freeze a new plan and make its first groups available for claim.
    ///
    /// # Errors
    /// Invalid workflow, change of mode on restart, or no usable Git repository.
    pub fn execute(&self, project: &Project) -> Result<Run> {
        let _guard = project.lock()?;
        let prior = self.previous_run.map(|id| project.status(Some(id))).transpose()?;
        let frozen = self.freeze(project, prior.as_ref())?;
        let id = self.begin(project, &frozen, prior.as_ref())?;
        tracing::info!(run_id=id,workflow=%self.name,"Started workflow");
        project.status(Some(id))
    }

    fn freeze(&self, project: &Project, prior: Option<&Run>) -> Result<Frozen> {
        let catalog = project.library().catalog()?;
        let workflow = catalog.workflow(&self.name)?;
        let mode = self
            .mode
            .as_deref()
            .or_else(|| prior.map(|r| r.header.mode.as_str()))
            .unwrap_or("full");
        if let Some(run) = prior {
            self.check_restart(run, mode)?;
        }
        let flow = workflow.schedule(&catalog.tasks, mode)?;
        let templates = serde_json::to_value(store::docs::all_templates(&project.root)?)?;
        Frozen::new(catalog, flow, mode.to_owned(), self.previous_run, templates)
    }

    fn check_restart(&self, run: &Run, mode: &str) -> Result<()> {
        ensure!(
            run.header.name == self.name && run.header.mode == mode,
            Error::invalid_argument("revisions must keep the original workflow and mode")
        );
        ensure!(
            !self.request.trim().is_empty() && self.request != run.header.request,
            Error::invalid_argument("supply the revised requirements")
        );
        run.can_restart()
    }

    fn begin(&self, project: &Project, frozen: &Frozen, prior: Option<&Run>) -> Result<i64> {
        let id = random_id()?;
        let git = project.git()?;
        let base = git.baseline(&id.to_string())?;
        let start = || {
            if let Some(run) = prior.filter(|r| r.header.status == "active") {
                crate::cleanup::release_run(project, run)?;
            }
            crate::database::lifecycle::begin(&project.db, id, &self.request, frozen, &base)
        };
        if let Err(e) = start() {
            git.cleanup(&id.to_string())?;
            return Err(e);
        }
        Ok(id)
    }
}

impl Apply {
    /// Accept a specific integrated result into the original checkout. Never stage it.
    ///
    /// # Errors
    /// Mismatched snapshot, unfinished work, or changes conflicting with local edits.
    pub fn execute(&self, project: &Project) -> Result<Run> {
        let _guard = project.lock()?;
        let (run, frozen) = crate::database::history::View::Stored.load(
            &project.db,
            &project.root,
            Some(self.run),
        )?;
        self.check_snapshot(&run)?;
        let git = project.git()?;
        crate::verify::apply(&git, &frozen, &run, &self.snapshot).map_err(|why| {
            if why.is::<snapshots::Conflict>() {
                why.context(Error::aborted(
                    "accepted changes conflict with local edits. Review the diff before applying",
                ))
            } else {
                why
            }
        })?;
        crate::database::lifecycle::applied(&project.db, self.run)?;
        tracing::info!(run_id=self.run,snapshot=%self.snapshot,"Applied workflow unstaged");
        project.status(Some(self.run))
    }
    fn check_snapshot(&self, run: &Run) -> Result<()> {
        ensure!(
            run.header.status == "review" && run.header.mode == "full",
            Error::failed_precondition("only a finished full run awaiting review can be applied")
        );
        ensure!(
            run.result()? == self.snapshot,
            Error::aborted("review the latest integrated snapshot before applying")
        );
        Ok(())
    }
}
