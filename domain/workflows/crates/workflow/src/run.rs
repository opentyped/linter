//! Read models for a run. Large bodies stay behind output references.
use crate::{Artifact, Kind};
use anyhow::{Context as _, Result};
use error::Error;
use serde::Serialize;
use serde_json::Value;

mod frozen;
mod stage;

pub(crate) use frozen::Frozen;
pub use stage::{Assignment, Checkpoint, Mandate, StageState};

pub(crate) const SUPERSEDED: &str = "superseded";

/// The same run identity and state appear in both the history and its detail view.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct RunHeader {
    /// Project-local positive ID.
    pub id: i64,
    /// Workflow ID.
    pub name: String,
    /// User request.
    pub request: String,
    /// Full, plan or review.
    pub mode: String,
    /// State of execution.
    pub status: String,
    /// Milliseconds since the Unix epoch.
    pub started_at: i64,
    /// Completion time.
    pub ended_at: Option<i64>,
}

/// A compact entry in the workflow history.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct RunSummary {
    /// Identity, request and current status.
    #[serde(flatten)]
    pub header: RunHeader,
    /// Current or most recently completed stage.
    pub stage: String,
    /// Completed stages.
    pub completed: usize,
    /// Total number of stages.
    pub total: usize,
}

/// Workflow history and the current set of delegable groups.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Run {
    /// Identity, request and current status.
    #[serde(flatten)]
    pub header: RunHeader,
    /// Earlier run when restarting from revised requirements.
    pub previous_run: Option<i64>,
    /// Original Git snapshot, including local edits.
    pub baseline: String,
    /// Ordered stages, including queued stages.
    pub stages: Vec<StageState>,
}

impl Run {
    pub(crate) fn current(&self) -> Result<&StageState> {
        self.stages.iter().find(|stage| stage.status == "active").with_context(|| {
            Error::failed_precondition(format!(
                "run {} is {} with no active stage",
                self.header.id, self.header.status
            ))
        })
    }

    pub(crate) fn active_assignment(&self, id: &str) -> Result<(&StageState, &Assignment)> {
        let stage = self.current()?;
        let item = stage.assignment(id)?;
        anyhow::ensure!(
            self.header.status == "active"
                && !matches!(item.status.as_str(), "waiting" | "complete"),
            Error::failed_precondition("assignment is not available")
        );
        Ok((stage, item))
    }

    pub(crate) fn assignment_range(&self, id: &str) -> Result<(&str, &str)> {
        let (stage, group) = self
            .stages
            .iter()
            .find_map(|s| Some((s, s.assignments.iter().find(|a| a.id == id)?)))
            .context(Error::not_found("unknown assignment in run"))?;
        let head = group
            .checkpoint
            .snapshot
            .as_deref()
            .context(Error::failed_precondition("assignment has no snapshot yet"))?;
        Ok((&stage.baseline, head))
    }

    pub(crate) fn stage_range(&self, position: usize) -> Result<(&str, &str)> {
        let stage = self
            .stages
            .iter()
            .find(|s| s.position == position)
            .context(Error::not_found("unknown stage"))?;
        let result = stage
            .snapshot
            .as_deref()
            .context(Error::failed_precondition("consolidate the stage first"))?;
        Ok((&stage.baseline, result))
    }

    /// One checkout can serve several readers. Preserve assignment order
    /// so the first outstanding claim determines the expected revision.
    pub(crate) fn checkouts(&self) -> impl Iterator<Item = (&str, &str)> {
        self.stages.iter().flat_map(|stage| {
            stage.assignments.iter().filter_map(|item| {
                let dir = item.worktree.as_deref()?;
                let head = item.checkpoint.snapshot.as_deref().unwrap_or(&stage.baseline);
                Some((dir, head))
            })
        })
    }

    /// Only accepted outputs from selected groups contribute to a later decision.
    pub(crate) fn latest_output(&self, id: &str, name: &str) -> Option<&Artifact> {
        self.results()
            .filter(|task| task.task == id)
            .find_map(|task| task.accepted()?.outputs.iter().find(|a| a.name == name))
    }

    /// Read only a selected, verified result with the shipped contract.
    /// A similarly named output on a local task cannot grant project access.
    pub(crate) fn evidence(&self, name: &str, kind: Kind) -> Result<Option<&Artifact>> {
        let defaults = crate::Library::released()?;
        Ok(self
            .results()
            .filter(|task| defaults.declares(&task.task, name, kind))
            .find_map(|task| task.accepted()?.outputs.iter().find(|a| a.name == name)))
    }

    fn results(&self) -> impl Iterator<Item = &crate::TaskState> {
        self.stages
            .iter()
            .rev()
            .flat_map(|stage| stage.contributions().rev())
            .flat_map(|group| group.tasks.iter().rev())
    }

    pub(crate) fn can_restart(&self) -> Result<()> {
        anyhow::ensure!(
            self.header.status != SUPERSEDED,
            Error::failed_precondition("restart the latest revision of this run")
        );
        anyhow::ensure!(
            self.header.status != "active"
                || self.current()?.assignments.iter().any(|a| a.status == "blocked"),
            Error::failed_precondition("complete or block the earlier run before restarting")
        );
        Ok(())
    }

    pub(crate) fn result(&self) -> Result<&str> {
        self.stages
            .last()
            .and_then(|stage| stage.snapshot.as_deref())
            .context(Error::failed_precondition("finish all stages before applying the run"))
    }
}

pub(crate) struct Evidence {
    pub artifacts: Vec<Artifact>,
    pub verification: Value,
    pub snapshot: String,
    pub proposal: Option<snapshots::Proposal>,
}
