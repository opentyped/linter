//! Fold ordered rows into the frozen schedule. An unchanged stage has no assignments,
//! a fresh assignment has no submissions and unsuccessful attempts have no outputs.
use crate::{
    Artifact, Assignment, Checkpoint, Context, Mandate, Stage, StageState, Submission, TaskRef,
    TaskState, builtin::CONSOLIDATE, run::Frozen, stage::COORDINATOR,
};
use anyhow::{Context as _, Result, ensure};
use rusqlite::{Connection, Row};
use std::path::Path;

const PROGRESS: &str = "
    SELECT s.position AS stage_position, s.id AS stage_id, s.name AS stage_name,
           s.status AS stage_status, s.baseline, s.snapshot AS stage_snapshot,
           a.id AS assignment_key, a.name AS assignment_name, a.role, a.agent,
           a.status AS assignment_status, a.snapshot, a.selected, a.integrated,
           t.position AS task_position, t.id AS submission_id, t.at, t.verdict, t.verification,
           o.id AS output_id, o.name AS output_name, o.kind, o.object, o.size
    FROM workflow_stage AS s
    LEFT JOIN workflow_assignment AS a ON a.stage_id = s.id
    LEFT JOIN workflow_submission AS t ON t.assignment_id = a.id
    LEFT JOIN workflow_output AS o ON o.submission_id = t.id
    WHERE s.run_id = ?1
    ORDER BY s.position, a.rowid, t.id, o.id";

fn unsigned<T: TryFrom<i64>>(row: &Row<'_>, column: &str) -> Result<T> {
    let value: i64 = row.get(column)?;
    T::try_from(value).ok().with_context(|| format!("invalid {column} value {value}"))
}

pub(super) fn counts(row: &Row<'_>) -> Result<(usize, usize)> {
    let completed = unsigned(row, "completed")?;
    let total = unsigned(row, "total")?;
    ensure!(completed <= total, "more completed stages than frozen stages");
    Ok((completed, total))
}

pub(super) fn read(db: &Connection, run: i64, schedule: &[Stage]) -> Result<Vec<StageState>> {
    let mut states: Vec<_> = schedule.iter().enumerate().map(|(i, s)| queued(i + 1, s)).collect();
    let mut query = db.prepare_cached(PROGRESS)?;
    let mut rows = query.query([run.to_string()])?;
    while let Some(row) = rows.next()? {
        let i = row.index("stage_position")?;
        let state = states.get_mut(i).context("unknown stage position")?;
        row.restore_stage(state)?;
        row.add_assignment(state, &schedule[i])?;
    }
    let last = states.iter().rposition(|s| s.id != 0).context("stored run has no stages")?;
    states[..=last].iter().try_for_each(validate)?;
    Ok(states)
}

fn queued(position: usize, stage: &Stage) -> StageState {
    StageState {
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

fn validate(stage: &StageState) -> Result<()> {
    ensure!(stage.id > 0, "gap in workflow stages");
    if stage.status == "unchanged" {
        ensure!(stage.assignments.is_empty(), "assignments on an unchanged stage");
        return Ok(());
    }
    let last = stage.assignments.last().context("stage has no assignments")?;
    ensure!(last.coordinator(), "missing coordinator");
    for item in &stage.assignments {
        let passed = item.tasks.iter().all(TaskState::passed);
        ensure!(passed == (item.status == "complete"), "inconsistent assignment {}", item.id);
    }
    Ok(())
}

pub(super) fn checkouts(stage: &mut StageState, root: &Path, frozen: &Frozen) -> Result<()> {
    for i in 0..stage.assignments.len() {
        let item = &stage.assignments[i];
        if matches!(item.status.as_str(), "active" | "blocked" | "conflict")
            && let Some(id) = stage.checkout_id(item, frozen)?
        {
            let path = crate::paths::checkout(root, id)?;
            if path.is_dir() {
                stage.assignments[i].worktree = Some(path.display().to_string());
            }
        }
    }
    Ok(())
}

trait ProgressRow {
    fn index(&self, column: &str) -> Result<usize>;
    fn restore_stage(&self, state: &mut StageState) -> Result<()>;
    fn add_assignment(&self, state: &mut StageState, definition: &Stage) -> Result<()>;
    fn assignment(&self, id: &str, stage: &Stage, index: usize) -> Result<Assignment>;
    fn checkpoint(&self) -> Result<Checkpoint>;
    fn add_submission(&self, item: &mut Assignment, id: i64) -> Result<()>;
    fn submission(&self, id: i64) -> Result<Submission>;
    fn artifact(&self, id: i64) -> Result<Artifact>;
}

impl ProgressRow for Row<'_> {
    fn index(&self, column: &str) -> Result<usize> {
        let position: usize = unsigned(self, column)?;
        position.checked_sub(1).with_context(|| format!("{column} starts at one"))
    }

    fn restore_stage(&self, state: &mut StageState) -> Result<()> {
        // The join repeats this stage for every assignment, attempt and output.
        if state.id != 0 {
            return Ok(());
        }
        ensure!(state.name == self.get_ref("stage_name")?.as_str()?, "unexpected stage name");
        state.id = self.get("stage_id")?;
        ensure!(state.id > 0, "invalid stored stage id");
        state.status = self.get("stage_status")?;
        state.baseline = self.get("baseline")?;
        state.snapshot = self.get("stage_snapshot")?;
        Ok(())
    }

    fn add_assignment(&self, state: &mut StageState, definition: &Stage) -> Result<()> {
        let Some(id) = self.get_ref("assignment_key")?.as_str_or_null()? else {
            return Ok(());
        };
        let items = &mut state.assignments;
        if items.last().is_none_or(|a| a.id != id) {
            items.push(self.assignment(id, definition, items.len())?);
        }
        if let Some(id) = self.get("submission_id")? {
            let item = items.last_mut().context("submission without assignment")?;
            self.add_submission(item, id)?;
        }
        Ok(())
    }

    fn assignment(&self, id: &str, stage: &Stage, index: usize) -> Result<Assignment> {
        let (name, role): (String, String) = (self.get("assignment_name")?, self.get("role")?);
        let (mandate, tasks) = if let Some(group) = stage.groups.get(index) {
            ensure!(role == "group" && name == group.name, "unexpected workflow group");
            let mandate = Mandate {
                objective: group.objective.clone(),
                context: group.context,
                scope: group.scope.clone(),
            };
            (mandate, occurrences(&group.tasks))
        } else {
            ensure!(role == COORDINATOR && name == COORDINATOR, "expected stage coordinator");
            let mandate = Mandate {
                objective: stage.coordinator_objective().into(),
                context: Context::Report,
                scope: Vec::new(),
            };
            (mandate, occurrences(&[TaskRef::Id(CONSOLIDATE.into())]))
        };
        Ok(Assignment {
            id: id.into(),
            name,
            role,
            mandate,
            agent: self.get("agent")?,
            status: self.get("assignment_status")?,
            checkpoint: self.checkpoint()?,
            worktree: None,
            tasks,
        })
    }

    fn checkpoint(&self) -> Result<Checkpoint> {
        Ok(Checkpoint {
            snapshot: self.get("snapshot")?,
            selected: self.get("selected")?,
            integrated: unsigned(self, "integrated")?,
        })
    }

    fn add_submission(&self, item: &mut Assignment, id: i64) -> Result<()> {
        let task = task_at(item, self.index("task_position")?)?;
        if task.attempts.last().is_none_or(|a| a.id != id) {
            ensure!(!task.passed(), "submission after a passed task");
            task.attempts.push(self.submission(id)?);
        }
        if let Some(id) = self.get("output_id")? {
            ensure!(task.passed(), "output on an unsuccessful submission");
            let attempt = task.attempts.last_mut().context("missing submission")?;
            attempt.outputs.push(self.artifact(id)?);
        }
        Ok(())
    }

    fn submission(&self, id: i64) -> Result<Submission> {
        Ok(Submission {
            id,
            at: self.get("at")?,
            verdict: self.get("verdict")?,
            verification: serde_json::from_str(self.get_ref("verification")?.as_str()?)?,
            outputs: Vec::new(),
        })
    }

    fn artifact(&self, id: i64) -> Result<Artifact> {
        Ok(Artifact {
            id,
            name: self.get("output_name")?,
            kind: self.get("kind")?,
            object: self.get("object")?,
            size: unsigned(self, "size")?,
        })
    }
}

fn task_at(item: &mut Assignment, index: usize) -> Result<&mut TaskState> {
    let (task, prior) = item
        .tasks
        .get_mut(..=index)
        .and_then(<[_]>::split_last_mut)
        .context("unknown task position")?;
    ensure!(prior.last().is_none_or(TaskState::passed), "submission before prior task passed");
    Ok(task)
}

fn occurrences(tasks: &[TaskRef]) -> Vec<TaskState> {
    tasks
        .iter()
        .enumerate()
        .map(|(i, task)| TaskState {
            position: i + 1,
            task: task.id().into(),
            title: None,
            alias: task.alias().into(),
            attempts: Vec::new(),
        })
        .collect()
}
