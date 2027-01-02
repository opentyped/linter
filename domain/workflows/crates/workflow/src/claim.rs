//! Allocate only active work. A stage shares one clean checkout between its readers.
use crate::database::assignments::{Progress, WriterSlots};
use crate::{Assignment, Brief, Consolidation, Project, Run, StageState, run::Frozen};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use snapshots::Worktree;
use store::resources::random_id;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Claim or resume an assignment. The checkout is allocated only when needed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// ID of a ready assignment, from status.
    pub assignment: String,
    /// Unique delegate identity supplied by the harness.
    pub agent: String,
    /// Group name chosen by the coordinator of a comparison stage.
    pub select: Option<String>,
}

impl Claim {
    /// Assign a ready group or resume the same delegate's work.
    ///
    /// # Errors
    /// Someone else owns the assignment, the stage is closed, or the checkout cannot be prepared.
    pub fn execute(&self, project: &Project) -> Result<Brief> {
        let _guard = project.lock()?;
        let (run, frozen) = project.locate(&self.assignment)?;
        let (stage, item) = self.validate(&run)?;
        let progress = self.assign(project, stage, item, &frozen)?;
        let review = item.coordinator() && item.needs_private_checkout(stage, &frozen)?;
        if review && stage.consolidation != Consolidation::Compare {
            let git = project.git()?;
            let dir = crate::paths::checkout(&project.root, &item.id)?;
            let tree = git.worktree(&dir);
            Merge { tree, run_id: run.header.id, progress }.resume(stage)?;
        }
        tracing::info!(run_id=run.header.id,assignment_id=%item.id,agent=%self.agent,"Claimed assignment");
        project.brief(&item.id)
    }

    fn validate<'a>(&self, run: &'a Run) -> Result<(&'a StageState, &'a Assignment)> {
        let stage = run.current()?;
        let item = stage.assignment(&self.assignment)?;
        ensure!(
            !self.agent.trim().is_empty() && self.agent.len() <= 128,
            Error::invalid_argument("provide a short delegate name")
        );
        ensure!(
            run.header.status == "active" && (item.status == "ready" || item.in_progress()),
            Error::failed_precondition("assignment is not ready to claim")
        );
        self.check_delegate(stage, item)?;
        self.check_selection(stage, item)?;
        Ok((stage, item))
    }

    fn check_delegate(&self, stage: &StageState, item: &Assignment) -> Result<()> {
        let conflict = stage
            .assignments
            .iter()
            .filter(|a| a.id != item.id)
            .any(|a| a.agent.as_ref() == Some(&self.agent));
        ensure!(
            !conflict && item.agent.as_ref().is_none_or(|a| a == &self.agent),
            Error::failed_precondition(
                "use separate identities for each group and the main agent's review"
            )
        );
        Ok(())
    }

    fn check_selection(&self, stage: &StageState, item: &Assignment) -> Result<()> {
        if item.coordinator() && stage.consolidation == Consolidation::Compare {
            let selected = self.select.as_ref().or(item.checkpoint.selected.as_ref());
            ensure!(
                stage.assignments.iter().any(|a| !a.coordinator() && Some(&a.name) == selected),
                Error::invalid_argument("select one completed alternative by group name")
            );
            ensure!(
                item.checkpoint.selected.is_none() || item.checkpoint.selected.as_ref() == selected,
                Error::failed_precondition("this coordinator already selected a group")
            );
        } else {
            ensure!(
                self.select.is_none(),
                Error::invalid_argument("select is only used to compare groups")
            );
        }
        Ok(())
    }

    fn assign<'a>(
        &self,
        project: &'a Project,
        stage: &StageState,
        item: &'a Assignment,
        frozen: &Frozen,
    ) -> Result<Progress<'a>> {
        let progress = Progress::new(&project.db, item);
        if item.status == "ready" {
            let base = self.allocate(project, stage, item, frozen)?;
            progress.claim(&self.agent, self.select.as_deref(), base.as_deref())?;
        } else if item.status == "blocked" {
            progress.resume()?;
        }
        Ok(progress)
    }

    fn allocate(
        &self,
        project: &Project,
        stage: &StageState,
        item: &Assignment,
        frozen: &Frozen,
    ) -> Result<Option<String>> {
        let Some(checkout) = stage.checkout(item, frozen)? else { return Ok(None) };
        let path = crate::paths::checkout(&project.root, checkout.owner)?;
        let git = project.git()?;
        let tree = git.worktree(&path);
        if checkout.private {
            WriterSlots::available(&project.db)?.require()?;
        }
        let base = self.baseline(stage)?;
        if path.exists() {
            tree.verify(base)?;
        } else {
            tree.allocate(base)?;
        }
        Ok(checkout.private.then(|| base.to_owned()))
    }

    fn baseline<'a>(&self, stage: &'a StageState) -> Result<&'a str> {
        let Some(name) = &self.select else { return Ok(&stage.baseline) };
        stage
            .assignments
            .iter()
            .find(|group| group.name == *name)
            .and_then(|group| group.checkpoint.snapshot.as_deref())
            .context("missing selected group snapshot")
    }
}

// Capture each successful merge. A retry resumes at the first unmerged group.
struct Merge<'a> {
    tree: Worktree<'a>,
    run_id: i64,
    progress: Progress<'a>,
}

impl Merge<'_> {
    fn resume(&mut self, stage: &StageState) -> Result<()> {
        if self.progress.item.status == "conflict" {
            if !self.tree.conflicts()?.is_empty() {
                return Ok(());
            }
            self.checkpoint()?;
        }
        self.merge_remaining(stage)
    }

    fn merge_remaining(&mut self, stage: &StageState) -> Result<()> {
        for sibling in stage.contributions().skip(self.progress.integrated) {
            let next = sibling.checkpoint.snapshot.as_deref().context("missing group snapshot")?;
            if !self.integrate(&stage.baseline, next)? {
                break;
            }
        }
        Ok(())
    }

    fn integrate(&mut self, base: &str, next: &str) -> Result<bool> {
        if next == base {
            self.progress.advance(None)?;
        } else if self.tree.integrate(base, next)?.is_empty() {
            self.checkpoint()?;
        } else {
            self.progress.conflict()?;
            return Ok(false);
        }
        Ok(true)
    }

    fn checkpoint(&mut self) -> Result<()> {
        let label = format!("merge/{}/{}", self.progress.item.id, random_id()?);
        let id = self.tree.capture(&self.run_id.to_string(), &label)?;
        self.progress.advance(Some(&id))
    }
}
