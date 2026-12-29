//! Publish project guidance against the frozen checklist in the document write transaction.
use super::{history, read_run};
use crate::{
    Run, design,
    setup::{APPROVAL, GOAL, NAMES, is_setup},
};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::Connection;
use std::path::Path;
use store::docs::{self, Input, WriteResult};

/// Check the requested workflow link and any required Goal approval before saving.
///
/// # Errors
/// Invalid document, read-only workflow, missing Goal approval or storage failure.
pub fn save(root: &Path, input: Input) -> WriteResult {
    // Older clients omit the link. A link retained by storage is not a new submission.
    let requested = input.workflow_id;
    docs::save_checked(root, input, |tx, id, body| check(tx, id, body, requested))
}

/// Append to an authored document, checking the complete resulting Goal.
///
/// # Errors
/// Document validation, storage or Goal approval failure.
pub fn append(root: &Path, id: &str, body: &str) -> WriteResult {
    docs::append_checked(root, id, body, |tx, id, body| check(tx, id, body, None))
}

fn check(db: &Connection, id: &str, body: &str, requested: Option<i64>) -> Result<()> {
    if let Some(key) = requested {
        let run = read_run(db, Some(key))?;
        ensure!(
            run.mode == "full",
            Error::failed_precondition("a read-only workflow cannot save project documents")
                .with("id", id)
                .with("run", key.to_string())
        );
        if id == "goal" && governs(&run) {
            ensure!(approved(&run, body), refusal(key));
            return Ok(());
        }
    }
    if id == "goal" {
        check_active(db, body)?;
    }
    Ok(())
}

fn governs(run: &Run) -> bool {
    run.links.document_id.is_some() && (run.name == design::SCOPE || is_setup(&run.name))
}

fn approved(run: &Run, body: &str) -> bool {
    let Some(change) = run.current().filter(|item| item.task.id == GOAL) else {
        return false;
    };
    let done =
        |id: &str| run.items.iter().rfind(|item| item.task.id == id && item.status == "done");
    matches!((done(design::GOAL_DRAFT), done(APPROVAL)), (Some(draft), Some(approval))
        if draft.position < approval.position && approval.position < change.position
            && draft.note == body)
}

fn refusal(run: i64) -> Error {
    Error::failed_precondition(format!(
        "publish the Goal at change/goal after human approval in run #{run}. The text must match the final design/goal proposal exactly"
    ))
    .with("id", "goal")
    .with("run", run.to_string())
}

fn check_active(db: &Connection, body: &str) -> Result<()> {
    let runs = history::active(db, &[design::SCOPE, NAMES[0], NAMES[1]])?;
    let mut pending = runs.iter().filter(|run| governs(run));
    if let Some(run) = pending.clone().next() {
        ensure!(pending.any(|run| approved(run, body)), refusal(run.id));
    }
    Ok(())
}
