//! Publish project guidance against the frozen checklist in the document write transaction.
use super::{history, read_run};
use crate::{
    Run, design,
    setup::{APPROVAL, GOAL, NAMES, is_setup},
};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, Transaction};
use std::path::Path;
use store::docs::{self, Input, WriteResult};

/// Check the requested workflow link and any required Goal approval before saving.
///
/// # Errors
/// Invalid document, read-only workflow, missing Goal approval or storage failure.
pub fn save(root: &Path, input: Input) -> WriteResult {
    let template = input.template.clone();
    docs::save_checked(root, input, |tx, id, body, assignment| {
        let run = assignment.map(|key| authorize(tx, key, id, &template)).transpose()?;
        check(tx, id, body, run.as_ref())
    })
}

/// Append to an authored document, checking the complete resulting Goal.
///
/// # Errors
/// Document validation, storage or Goal approval failure.
pub fn append(root: &Path, id: &str, body: &str) -> WriteResult {
    docs::append_checked(root, id, body, |tx, id, body| check(tx, id, body, None))
}

fn check(db: &Transaction<'_>, id: &str, body: &str, run: Option<&Run>) -> Result<()> {
    if id == "goal" {
        if let Some(run) = run.filter(|run| governs(run)) {
            ensure!(approved(run, body), refusal(run));
        } else {
            check_active(db, body)?;
        }
    }
    Ok(())
}

fn authorize(db: &Connection, key: i64, id: &str, template: &str) -> Result<Run> {
    let run = read_run(db, Some(key))?;
    ensure!(
        permits(&run, template),
        denied(&run, id, "a read-only workflow cannot save project documents")
    );
    Ok(run)
}

fn permits(run: &Run, template: &str) -> bool {
    if run.mode != "full" || run.links.superseded_by.is_some() || design::annotates(&run.name) {
        return false;
    }
    // Older checklists predate managed stages.
    if run.links.document_id.is_none() {
        return true;
    }
    let Some(item) = run.current().filter(|item| item.unblocked()) else { return false };
    if run.name == design::SCOPE {
        return scope_permits(run, &item.task.id, template);
    }
    item.task.id.starts_with("change/")
}

fn scope_permits(run: &Run, task: &str, template: &str) -> bool {
    match task {
        GOAL => matches!(template, "goal" | "use-case") && proposal(run).is_some(),
        design::INSTRUCTIONS => {
            !matches!(template, "goal" | "use-case")
                && run.items.iter().any(|i| i.task.id == GOAL && i.status == "done")
        }
        _ => false,
    }
}

fn governs(run: &Run) -> bool {
    run.links.document_id.is_some() && (run.name == design::SCOPE || is_setup(&run.name))
}

fn approved(run: &Run, body: &str) -> bool {
    run.current().is_some_and(|item| item.unblocked() && item.task.id == GOAL)
        && proposal(run) == Some(body)
}

// Older checklists have no managed proposal to verify.
pub(super) fn expected(run: &Run) -> Result<Option<&str>> {
    if run.links.document_id.is_none() {
        return Ok(None);
    }
    let text = proposal(run);
    ensure!(text.is_some(), refusal(run));
    Ok(text)
}

// Frozen checklists may schedule another draft after approval, even after change/goal.
fn proposal(run: &Run) -> Option<&str> {
    let completed = |id: &str| {
        run.items.iter().rfind(|item| item.task.id == id).filter(|item| item.status == "done")
    };
    let draft = completed(design::GOAL_DRAFT)?;
    let approval = completed(APPROVAL)?;
    let change = run.items.iter().find(|item| item.task.id == GOAL)?;
    (draft.position < approval.position && approval.position < change.position)
        .then_some(draft.note.as_str())
}

fn refusal(run: &Run) -> Error {
    let message = format!(
        "Run #{} requires human approval of the final design/goal before change/goal. Save that text exactly. If a draft follows approval, block this task and start a revision.",
        run.id
    );
    denied(run, "goal", message)
}

fn denied(run: &Run, id: &str, fallback: impl Into<String>) -> Error {
    let managed = id == "goal" && run.mode == "full" && governs(run);
    let blocked = run.current().filter(|item| item.task.id == GOAL && item.status == "blocked");
    let message = match blocked {
        Some(item) if managed && proposal(run).is_some() => item.action(&run.name).into(),
        _ => fallback.into(),
    };
    Error::failed_precondition(message).with("id", id).with("run", run.id.to_string())
}

fn check_active(db: &Connection, body: &str) -> Result<()> {
    let runs = history::active(db, &[design::SCOPE, NAMES[0], NAMES[1]])?;
    let mut pending = runs.iter().filter(|run| governs(run));
    if let Some(run) = pending.clone().next() {
        ensure!(pending.any(|run| approved(run, body)), refusal(run));
    }
    Ok(())
}
