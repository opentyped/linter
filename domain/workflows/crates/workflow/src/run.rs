//! Read models for a run. Large bodies stay behind output references.
use crate::{
    Artifact, Catalog, Consolidation, Context, StageHeading, Workflow, builtin, stage::COORDINATOR,
};
use anyhow::{Context as _, Result};
use error::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) const SUPERSEDED: &str = "superseded";

/// Frozen, reachable definitions. Local edits affect subsequent runs only.
#[derive(Serialize, Deserialize)]
pub(crate) struct Frozen {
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
    ) -> Self {
        let mut tasks = flow.stages.iter().flat_map(crate::Stage::tasks).collect::<BTreeSet<_>>();
        tasks.insert(builtin::CONSOLIDATE);
        catalog.tasks.retain(|task| tasks.contains(task.id.as_str()));
        let skills: BTreeSet<_> =
            catalog.tasks.iter().flat_map(|task| task.skills.iter()).collect();
        catalog.skills.retain(|skill| skill.preload || skills.contains(&skill.id));
        catalog.workflows = vec![flow];
        catalog.origins.clear();
        Self { catalog, mode, previous_run, templates }
    }

    pub(crate) fn template(&self, id: &str) -> Result<&Value> {
        self.templates
            .as_array()
            .and_then(|list| list.iter().find(|t| t["id"] == id))
            .context("missing frozen template")
    }

    pub(crate) fn group(&self, stage: &StageState, item: &Assignment) -> Result<&crate::Group> {
        self.flow()?
            .stages
            .get(stage.position - 1)
            .and_then(|s| s.groups.iter().find(|g| g.name == item.name))
            .context("missing group in frozen workflow")
    }

    pub(crate) fn flow(&self) -> Result<&Workflow> {
        self.catalog.workflows.first().context("missing frozen workflow")
    }
}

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
    /// Groups and their coordinator, ordered as in the definition.
    pub assignments: Vec<Assignment>,
    #[serde(skip)]
    pub(crate) id: i64,
}

impl StageState {
    pub(crate) fn owner_consent(&self) -> Option<(&Assignment, &Artifact)> {
        self.contributions().find_map(|owner| {
            let task = owner.tasks.first().filter(|task| task.task == builtin::APPROVAL)?;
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
    pub(crate) fn coordinator(&self) -> bool {
        self.name == COORDINATOR
    }
    pub(crate) fn pending(&self) -> Result<&TaskState> {
        self.tasks
            .iter()
            .find(|task| !task.passed())
            .context(Error::failed_precondition("all tasks in this assignment are complete"))
    }
}

/// Attempts for one task occurrence. Positions restart in each assignment.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct TaskState {
    /// One-based position.
    pub position: usize,
    /// Task ID.
    pub task: String,
    /// Display name from the frozen task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Occurrence name.
    pub alias: String,
    /// All attempts in chronological order.
    pub attempts: Vec<Submission>,
}

impl TaskState {
    pub(crate) fn passed(&self) -> bool {
        self.accepted().is_some()
    }

    pub(crate) fn omissions(&self) -> impl Iterator<Item = (&str, &str)> {
        self.accepted()
            .and_then(|a| a.verification["omitted"].as_object())
            .into_iter()
            .flatten()
            .filter_map(|(name, reason)| Some((name.as_str(), reason.as_str()?)))
    }

    pub(crate) fn accepted(&self) -> Option<&Submission> {
        self.attempts.last().filter(|attempt| attempt.verdict == "passed")
    }
}

/// Recorded verification of one attempt.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Submission {
    /// Attempt ID.
    pub id: i64,
    /// Time of submission.
    pub at: i64,
    /// Passed, rejected or blocked.
    pub verdict: String,
    /// Checks, exclusions and small diagnostics.
    pub verification: Value,
    /// References to the submitted data and changes.
    pub outputs: Vec<Artifact>,
}

pub(crate) struct Evidence {
    pub artifacts: Vec<Artifact>,
    pub verification: Value,
    pub snapshot: String,
    pub proposal: Option<snapshots::Proposal>,
}

impl StageState {
    pub(crate) fn checkout_id<'a>(
        &'a self,
        item: &'a Assignment,
        frozen: &Frozen,
    ) -> Result<Option<&'a str>> {
        if item.writable(self, frozen)? {
            return Ok(Some(&item.id));
        }
        if item.mandate.context != Context::Project {
            return Ok(None);
        }
        self.first_reader(frozen).map(Some)
    }

    fn first_reader(&self, frozen: &Frozen) -> Result<&str> {
        for reader in self.assignments.iter().filter(|a| a.mandate.context == Context::Project) {
            if !reader.writable(self, frozen)? {
                return Ok(&reader.id);
            }
        }
        anyhow::bail!("missing reader for a shared checkout")
    }
}

impl Assignment {
    pub(crate) fn writable(&self, current: &StageState, frozen: &Frozen) -> Result<bool> {
        if self.coordinator() {
            return Ok(current.assignments.iter().any(|a| {
                !a.coordinator()
                    && a.checkpoint.snapshot.as_ref().is_some_and(|s| s != &current.baseline)
            }));
        }
        let group = frozen.group(current, self)?;
        Ok(group.writable(&frozen.catalog.tasks))
    }
}
