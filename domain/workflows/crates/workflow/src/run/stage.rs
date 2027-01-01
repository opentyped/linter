//! Stage contributions, task access and checkout ownership for a running workflow.
use super::frozen::Frozen;
use crate::{Artifact, Consolidation, Context, Stage, StageHeading, TaskState, stage::COORDINATOR};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde::Serialize;

/// The common input and the sole integrated output of a stage.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct StageState {
    /// One-based stage number.
    pub position: usize,
    /// Stable name.
    pub name: String,
    /// Display text when the run started.
    #[serde(flatten)]
    pub heading: StageHeading,
    /// Queued, active, complete or unchanged when the policy needed no approval.
    pub status: String,
    /// Expected method of reconciliation.
    pub consolidation: Consolidation,
    /// Common starting snapshot.
    pub baseline: String,
    /// Accepted output snapshot.
    pub snapshot: Option<String>,
    /// Ordered groups followed by the lead's review for parallel work.
    pub assignments: Vec<Assignment>,
    #[serde(skip)]
    pub(crate) id: i64,
}

impl StageState {
    pub(crate) fn queued(position: usize, stage: &Stage) -> Self {
        Self {
            id: 0,
            position,
            name: stage.name.clone(),
            heading: stage.heading.clone(),
            status: "queued".into(),
            consolidation: stage.consolidation,
            baseline: String::new(),
            snapshot: None,
            assignments: Vec::new(),
        }
    }

    pub(crate) fn validate_progress(&self, expected: usize) -> Result<()> {
        ensure!(self.id > 0, "gap in workflow stages");
        if self.status == "unchanged" {
            ensure!(self.assignments.is_empty(), "assignments on an unchanged stage");
            return Ok(());
        }
        ensure!(
            self.assignments.len() == expected,
            "stage assignments differ from the frozen schedule"
        );
        for item in &self.assignments {
            let passed = item.tasks.iter().all(TaskState::passed);
            ensure!(passed == (item.status == "complete"), "inconsistent assignment {}", item.id);
        }
        Ok(())
    }

    pub(crate) fn direct(&self) -> bool {
        self.assignments.len() == 1
    }

    pub(crate) fn owner_consent(&self) -> Option<(&Assignment, &Artifact)> {
        self.contributions().find_map(|owner| {
            let task = owner.tasks.first().filter(|task| task.approval)?;
            let consent = task.accepted()?.outputs.iter().find(|a| a.name == "consent")?;
            Some((owner, consent))
        })
    }

    pub(crate) fn visible_to<'a>(
        &'a self,
        reader: &'a Assignment,
    ) -> impl Iterator<Item = &'a Assignment> {
        let own_stage = self.assignments.iter().any(|g| g.id == reader.id);
        self.assignments.iter().filter(move |g| {
            if own_stage { reader.coordinator() || g.id == reader.id } else { self.includes(g) }
        })
    }

    pub(crate) fn includes(&self, group: &Assignment) -> bool {
        let selection = self
            .assignments
            .iter()
            .find(|a| a.coordinator())
            .and_then(|a| a.checkpoint.selected.as_ref());
        group.coordinator() || selection.is_none_or(|name| name == &group.name)
    }

    pub(crate) fn contributions(&self) -> impl DoubleEndedIterator<Item = &Assignment> {
        self.assignments.iter().filter(|group| !group.coordinator() && self.includes(group))
    }

    pub(crate) fn assignment(&self, id: &str) -> Result<&Assignment> {
        self.assignments
            .iter()
            .find(|a| a.id == id)
            .context(Error::not_found("unknown assignment in current stage"))
    }
    /// A blocked sibling still owns its share of the checkout.
    pub(crate) fn idle_checkout<'a>(&self, finished: &'a Assignment) -> Option<&'a str> {
        let path = finished.worktree.as_deref()?;
        let shared = self.assignments.iter().any(|other| {
            other.id != finished.id
                && other.worktree == finished.worktree
                && matches!(other.status.as_str(), "active" | "blocked")
        });
        (!shared).then_some(path)
    }

    pub(crate) fn checkout<'a>(
        &'a self,
        item: &'a Assignment,
        frozen: &Frozen,
    ) -> Result<Option<Checkout<'a>>> {
        if item.needs_private_checkout(self, frozen)? {
            return Ok(Some(Checkout { owner: &item.id, private: true }));
        }
        if item.mandate.context != Context::Project {
            return Ok(None);
        }
        Ok(Some(Checkout { owner: self.first_reader(frozen)?, private: false }))
    }

    fn first_reader(&self, frozen: &Frozen) -> Result<&str> {
        for reader in self.assignments.iter().filter(|a| a.mandate.context == Context::Project) {
            if !reader.needs_private_checkout(self, frozen)? {
                return Ok(&reader.id);
            }
        }
        anyhow::bail!("missing reader for a shared checkout")
    }
}

/// Work assigned to the delegate, frozen when the run starts.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Mandate {
    /// What this assignment contributes.
    pub objective: String,
    /// Available context.
    pub context: Context,
    /// Allowed changes.
    pub scope: Vec<String>,
}

/// Immutable snapshot and the progress of a merge or selection.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Checkpoint {
    /// Last retained checkpoint.
    pub snapshot: Option<String>,
    /// Alternative selected for comparison.
    pub selected: Option<String>,
    #[serde(skip)]
    pub(crate) integrated: usize,
}

/// A single agent's ordered tasks.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Assignment {
    /// Unique assignment key.
    pub id: String,
    /// Local group name.
    pub name: String,
    /// Group or coordinator.
    pub role: String,
    /// What the frozen definition permits.
    #[serde(flatten)]
    pub mandate: Mandate,
    /// Assigned agent, if claimed.
    pub agent: Option<String>,
    /// Waiting, ready, active, blocked, conflict or complete.
    pub status: String,
    /// The latest accepted state of work.
    #[serde(flatten)]
    pub checkpoint: Checkpoint,
    /// Path to a live checkout, when this group needs one.
    pub worktree: Option<String>,
    /// Task evidence and attempts, in order.
    pub tasks: Vec<TaskState>,
}

impl Assignment {
    /// Resolve a zero-based occurrence. A repeated task ID can refer to several positions.
    pub(crate) fn task_for_submission(&mut self, index: usize) -> Result<&mut TaskState> {
        let (task, prior) = self
            .tasks
            .get_mut(..=index)
            .and_then(<[_]>::split_last_mut)
            .context("unknown task position")?;
        ensure!(prior.last().is_none_or(TaskState::passed), "submission before prior task passed");
        Ok(task)
    }

    pub(crate) fn coordinator(&self) -> bool {
        self.name == COORDINATOR
    }

    pub(crate) fn in_progress(&self) -> bool {
        matches!(self.status.as_str(), "active" | "blocked" | "conflict")
    }

    pub(crate) fn pending(&self) -> Result<&TaskState> {
        self.tasks
            .iter()
            .find(|task| !task.passed())
            .context(Error::failed_precondition("all tasks in this assignment are complete"))
    }

    /// Find this assignment's group in the frozen schedule.
    pub(crate) fn definition<'a>(
        &self,
        stage: &StageState,
        frozen: &'a Frozen,
    ) -> Result<&'a crate::Group> {
        frozen
            .flow()?
            .stages
            .get(stage.position - 1)
            .and_then(|s| s.groups.iter().find(|g| g.name == self.name))
            .context("missing group in frozen workflow")
    }

    /// An assignment can hold a private checkout while its current task is read-only.
    pub(crate) fn task_writable(&self, stage: &StageState, frozen: &Frozen) -> Result<bool> {
        if self.coordinator() {
            return self.needs_private_checkout(stage, frozen);
        }
        Ok(crate::Task::find(&frozen.catalog.tasks, &self.pending()?.task)?.writes())
    }

    pub(crate) fn needs_private_checkout(
        &self,
        current: &StageState,
        frozen: &Frozen,
    ) -> Result<bool> {
        if self.coordinator() {
            return Ok(current.assignments.iter().any(|a| {
                !a.coordinator()
                    && a.checkpoint.snapshot.as_ref().is_some_and(|s| s != &current.baseline)
            }));
        }
        let group = self.definition(current, frozen)?;
        Ok(group.writable(&frozen.catalog.tasks))
    }
}

pub(crate) struct Checkout<'a> {
    pub(crate) owner: &'a str,
    pub(crate) private: bool,
}
