//! Worktrees are leases. Keep Git snapshots until explicit disposal of a finished run.
use crate::{Assignment, Project, Run, StageState};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use snapshots::Repository;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::Path,
};
use store::local;

/// Submission and cancellation must never operate on the same checkout together.
pub(crate) struct CheckoutLease(File);

impl CheckoutLease {
    pub(crate) fn acquire(dir: &Path) -> Result<Self> {
        let file = File::open(dir.join(".git"))?;
        file.try_lock().context(Error::aborted("another submission is in progress"))?;
        Ok(Self(file))
    }
}

impl Drop for CheckoutLease {
    fn drop(&mut self) {
        // A concurrently spawning child can briefly keep the file open after close.
        drop(self.0.unlock());
    }
}

pub(crate) fn release_idle(
    git: &Repository,
    item: &Assignment,
    current: &StageState,
    head: &str,
) -> Result<()> {
    let Some(dir) = item.worktree.as_deref() else {
        return Ok(());
    };
    let shared = current.assignments.iter().any(|a| {
        a.id != item.id
            && a.worktree == item.worktree
            && matches!(a.status.as_str(), "active" | "blocked")
    });
    if !shared {
        release(git, Path::new(dir), head)?;
    }
    Ok(())
}

const LOCKS: &[&str] = &[
    store::docs::LOCK,
    store::annotations::LOCK,
    "global.lock",
    store::resources::CATALOG_LOCK,
    local::APPLY_LOCK,
    crate::database::LOCK,
];

fn disposable(path: &Path) -> bool {
    if path.parent() != Some(Path::new(local::LOCAL)) {
        return false;
    }
    path.file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|name| LOCKS.contains(&name) || local::DATABASE_FILES.contains(&name))
}

// Run before updating Git HEAD. A failed cleanup must leave the agent's staged edits intact.
pub(crate) fn preflight(git: &Repository, dir: &Path) -> Result<()> {
    let local = dir.join(local::LOCAL);
    if local.try_exists()? {
        local::inspect(&local)?;
    }
    git.worktree(dir).check_ignored(disposable).context(Error::failed_precondition(
        "move ignored files out of the assignment before finishing",
    ))
}

fn release(git: &Repository, dir: &Path, head: &str) -> Result<()> {
    git.worktree(dir).verify(head)?;
    let local = dir.join(local::LOCAL);
    if local.try_exists()? {
        local::inspect(&local)?;
        for item in fs::read_dir(&local)? {
            let file = item?;
            if file.file_type()?.is_file() && disposable(file.path().strip_prefix(dir)?) {
                fs::remove_file(file.path())?;
            }
        }
    }
    git.worktree(dir).release(head)
}

/// Cancel a run. Keep submitted evidence, refuse to discard any unsubmitted edits.
///
/// # Errors
/// The run is closed, a delegate is submitting, or a worktree is dirty.
pub fn cancel(project: &Project, id: i64) -> Result<Run> {
    let _guard = project.lock()?;
    let run = project.status(Some(id))?;
    ensure!(
        matches!(run.header.status.as_str(), "active" | "review"),
        Error::failed_precondition("run is already closed")
    );
    release_run(project, &run)?;
    crate::database::lifecycle::cancel_run(&project.db, id)?;
    tracing::info!(run_id = id, "Cancelled workflow");
    project.status(Some(id))
}

pub(crate) fn release_run(project: &Project, run: &Run) -> Result<()> {
    let git = project.git()?;
    let mut leases = BTreeMap::new();
    for stage in &run.stages {
        for item in &stage.assignments {
            let Some(dir) = item.worktree.as_deref() else {
                continue;
            };
            if leases.contains_key(dir) {
                continue;
            }
            let expected = item.checkpoint.snapshot.as_deref().unwrap_or(&stage.baseline);
            let path = Path::new(dir);
            git.worktree(path).verify(expected).context(Error::failed_precondition(format!(
                "save or revert unsubmitted edits in {dir} before closing this run"
            )))?;
            let lease = CheckoutLease::acquire(path)?;
            preflight(&git, path)?;
            leases.insert(dir, (expected, lease));
        }
    }
    for (dir, (head, _lease)) in leases {
        release(&git, Path::new(dir), head)?;
    }
    Ok(())
}

/// Drop local history and private refs for a closed run. Never change the project files.
///
/// # Errors
/// Active runs, remaining worktrees or unavailable Git storage.
pub fn forget(project: &Project, id: i64) -> Result<()> {
    let _guard = project.lock()?;
    let run = project.status(Some(id))?;
    ensure!(
        matches!(
            run.header.status.as_str(),
            "complete" | "applied" | "cancelled" | crate::run::SUPERSEDED
        ),
        Error::failed_precondition("cancel or finish the run first")
    );
    ensure!(
        run.stages.iter().flat_map(|s| &s.assignments).all(|a| a.worktree.is_none()),
        Error::failed_precondition("release all worktrees first")
    );
    project.git()?.cleanup(&id.to_string())?;
    if let Some(used) = crate::database::outputs::remove_history(&project.db, id)? {
        collect_outputs(project, &used)?;
    }
    tracing::info!(run_id = id, "Discarded run history");
    Ok(())
}

fn collect_outputs(project: &Project, used: &BTreeSet<String>) -> Result<()> {
    let dir = project.root.join(local::LOCAL).join("outputs");
    if !dir.try_exists()? {
        return Ok(());
    }
    local::inspect(&dir)?;
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let digest = entry.file_name();
        let Some(name) = digest.to_str() else {
            continue;
        };
        if name.len() == 64
            && name.bytes().all(|b| b.is_ascii_hexdigit())
            && entry.file_type()?.is_file()
            && !used.contains(name)
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
