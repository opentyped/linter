//! A rejected attempt remains visible and never advances the assignment.
use crate::{
    Project, Run, Task,
    database::submission::{Advance, Entry},
    integration::Integration,
    run::Evidence,
    verify::Attempt,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::json;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Submit only the current occurrence. Git supplies any patch automatically.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Submit {
    /// Claimed assignment.
    pub assignment: String,
    /// Current one-based task position, preventing accidental resubmission.
    pub position: usize,
    /// Data by output name. Document outputs take an ID and annotations take an array of IDs.
    #[serde(default)]
    pub outputs: BTreeMap<String, Value>,
    /// Reasons for omitting individual optional outputs.
    #[serde(default)]
    pub omitted: BTreeMap<String, String>,
    /// Instead of delivering outputs, pause here with a specific reason.
    pub blocked: Option<String>,
}

/// Record a person's approval of an exact proposal through the CLI or UI.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Approve {
    /// Approval assignment.
    pub assignment: String,
    /// Digest shown with the proposed outputs.
    pub digest: String,
}

impl Submit {
    /// Verify the pending task, retain its outputs and advance only on success.
    ///
    /// # Errors
    /// The assignment, ordinal, outputs or current worktree do not satisfy the task.
    pub fn execute(&self, project: &Project) -> Result<Run> {
        let (run, frozen) = project.locate(&self.assignment)?;
        let attempt = Attempt::new(project, &run, &frozen, &self.assignment)?;
        let task = self.current(&attempt)?;
        let _checkout = attempt.exclusive()?;
        if let Some(reason) = &self.blocked {
            self.block(&attempt, reason)?;
            return project.status(Some(run.header.id));
        }
        ensure!(
            !task.approval(),
            Error::permission_denied("approval is a user action in the UI or CLI")
        );
        publish(&attempt, self.verify(&attempt, task))
    }

    fn current<'a>(&self, attempt: &Attempt<'a>) -> Result<&'a Task> {
        ensure!(
            attempt.item.status == "active"
                && (!attempt.item.coordinator() || self.blocked.is_some()),
            Error::failed_precondition("claim an available task group before submitting")
        );
        let occurrence = attempt.item.pending()?;
        ensure!(
            self.position == occurrence.position,
            Error::aborted("task position changed. Read the current assignment")
        );
        Task::find(&attempt.frozen.catalog.tasks, &occurrence.task)
    }

    fn block(&self, attempt: &Attempt<'_>, reason: &str) -> Result<()> {
        ensure!(
            !reason.trim().is_empty()
                && reason.len() <= 4096
                && self.outputs.is_empty()
                && self.omitted.is_empty(),
            Error::invalid_argument("provide only a short reason when blocking an assignment")
        );
        reject(attempt, "blocked", reason)
    }
}

impl Approve {
    /// Confirm only the proposal the owner reviewed. No agent RPC exposes this operation.
    ///
    /// # Errors
    /// The assignment is closed or the supplied digest does not match.
    pub fn execute(&self, project: &Project) -> Result<Run> {
        let (run, frozen) = project.locate(&self.assignment)?;
        let attempt = Attempt::new(project, &run, &frozen, &self.assignment)?;
        ensure!(
            matches!(attempt.item.status.as_str(), "ready" | "active" | "blocked"),
            Error::failed_precondition("this assignment is not awaiting approval")
        );
        let brief = project.brief(&self.assignment)?;
        ensure!(
            brief.current.approval.as_ref() == Some(&self.digest),
            Error::aborted("review the exact proposal before approving")
        );
        let submission = self.consent(&brief.current.task, brief.current.position)?;
        publish(&attempt, submission.verify(&attempt, &brief.current.task))
    }
    fn consent(&self, task: &Task, position: usize) -> Result<Submit> {
        let name = task.outputs.keys().next().context("missing approval output")?;
        Ok(Submit {
            assignment: self.assignment.clone(),
            position,
            outputs: [(name.clone(), json!({"digest":self.digest}))].into(),
            omitted: BTreeMap::new(),
            blocked: None,
        })
    }
}

fn entry<'a>(attempt: &'a Attempt<'a>, run: &'a Run) -> Result<Entry<'a>> {
    let stage = run.current()?;
    let item = stage.assignment(&attempt.item.id)?;
    ensure!(
        item.pending()?.position == attempt.item.pending()?.position
            && item.status == attempt.item.status,
        Error::aborted("the assignment changed during verification")
    );
    Ok(Entry {
        run_id: run.header.id,
        stage,
        item,
        frozen: attempt.frozen,
        complete: item.tasks.len() == item.pending()?.position,
    })
}

fn reject(attempt: &Attempt<'_>, verdict: &str, message: &str) -> Result<()> {
    let _guard = attempt.project.lock()?;
    let current = attempt.project.status(Some(attempt.run.header.id))?;
    entry(attempt, &current)?.reject(
        &attempt.project.db,
        verdict,
        &message.chars().take(4096).collect::<String>(),
    )
}

fn transition(attempt: &Attempt<'_>, evidence: &Evidence) -> Result<Advance> {
    let snapshot = &evidence.snapshot;
    let stages = &attempt.frozen.flow()?.stages;
    let next = attempt.stage.position;
    let skip_approval =
        stages.get(next).is_some_and(|s| s.when == Some(crate::Condition::PolicyChanged))
            && attempt.policy_unchanged(evidence)?;
    let review = next + usize::from(skip_approval) == stages.len()
        && attempt.run.header.mode == "full"
        && !attempt.git.changes(&attempt.run.baseline, snapshot)?.changed()?.is_empty();
    Ok(Advance { skip_approval, review })
}

pub(crate) fn publish(attempt: &Attempt<'_>, result: Result<Evidence>) -> Result<Run> {
    let evidence = checked(attempt, result)?;
    let project = attempt.project;
    let _guard = project.lock()?;
    let run = project.status(Some(attempt.run.header.id))?;
    let entry = entry(attempt, &run)?;
    let complete = entry.complete;
    let item = entry.item;
    let task = &item.pending()?.task;
    Publication { attempt, entry, evidence }.commit()?;
    tracing::info!(run_id=run.header.id,assignment_id=%item.id,%task,complete,"Verified submission");
    project.status(Some(run.header.id))
}

fn checked(attempt: &Attempt<'_>, result: Result<Evidence>) -> Result<Evidence> {
    let Err(error) = result else { return result };
    let unavailable = error
        .downcast_ref::<Error>()
        .is_some_and(|e| e.reason.as_deref() == Some(crate::verify::UNAVAILABLE));
    reject(attempt, if unavailable { "blocked" } else { "rejected" }, &error.to_string())?;
    Err(error)
}

struct Publication<'a> {
    attempt: &'a Attempt<'a>,
    entry: Entry<'a>,
    evidence: Evidence,
}

impl Publication<'_> {
    // A group that reverted its edits publishes the baseline. Its worktree still points at
    // the proposed commit, which must be checked before release.
    fn finish(&mut self) -> Result<()> {
        let base = &self.entry.stage.baseline;
        let head = &self.evidence.snapshot;
        let git = &self.attempt.git;
        if head != base && git.changes(base, head)?.changed()?.is_empty() {
            self.evidence.snapshot.clone_from(base);
        }
        if let Some(path) = self.entry.item.worktree.as_deref() {
            crate::cleanup::preflight(git, std::path::Path::new(path))?;
        }
        Ok(())
    }

    fn commit(mut self) -> Result<()> {
        let head = self.evidence.snapshot.clone();
        if self.entry.complete {
            self.finish()?;
        }
        let next = if self.entry.complete
            && (self.entry.stage.direct() || self.entry.item.coordinator())
        {
            Some(transition(self.attempt, &self.evidence)?)
        } else {
            None
        };
        let tx = self.attempt.project.db.unchecked_transaction()?;
        self.entry.accept(&tx, &self.evidence, next)?;
        self.release(&head)?;
        tx.commit()?;
        Ok(())
    }

    fn release(self, head: &str) -> Result<()> {
        let git = &self.attempt.git;
        if let Some(candidate) = self.evidence.proposal {
            candidate.accept(git.worktree(self.attempt.dir()?))?;
        }
        if self.entry.complete {
            crate::cleanup::release_idle(git, self.entry.item, self.entry.stage, head)?;
        }
        Ok(())
    }
}

impl Submit {
    fn verify(&self, attempt: &Attempt<'_>, task: &Task) -> Result<Evidence> {
        self.validate(task)?;
        let mut delivery = attempt.prepare(task, &self.outputs, &self.omitted)?;
        Integration::check_writer(attempt, task, &delivery.result, &mut delivery.queued)?;
        delivery.finish(task, &self.omitted)
    }
    fn validate(&self, task: &Task) -> Result<()> {
        for name in self.outputs.keys().chain(self.omitted.keys()) {
            ensure!(
                task.outputs.contains_key(name),
                Error::invalid_argument(format!("unexpected output {name}"))
            );
        }
        for (name, output) in &task.outputs {
            let supplied = self.outputs.contains_key(name);
            if let Some(reason) = self.omitted.get(name) {
                output.omit(name, reason, supplied)?;
            } else {
                output.require(name, supplied)?;
            }
        }
        Ok(())
    }
}
