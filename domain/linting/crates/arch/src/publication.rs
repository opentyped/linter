//! A writer holds the project guard from the first decision about pins through publication.
use std::{fs, path::Path};

use anyhow::{Result, ensure};
use download::Cache;
use error::Error;
use hash::Sha256;
use spec::{Lock, Stored as _};

use crate::{
    database,
    draft::Draft,
    errors::NoLock,
    files::{approval_file, check_spec, existing, filesystem},
    pinning::repin,
};

#[derive(Clone, Copy)]
pub(crate) enum Export {
    Approve,
    Existing,
}

/// Exclusive access to the project spec and its pins. Take this before a database transaction.
pub struct SpecWriter<'a> {
    root: &'a Path,
    _guard: same_file::Handle,
}

impl<'a> SpecWriter<'a> {
    /// Wait for any earlier change to the same project.
    ///
    /// # Errors
    /// If the guard is linked, inaccessible or cannot be locked.
    pub fn acquire(root: &'a Path) -> Result<Self> {
        let guard = approval_file(root, |file| file.lock().map_err(filesystem))?;
        Ok(Self { root, _guard: guard })
    }

    /// Take the spec guard without waiting while a workflow transaction is open.
    ///
    /// # Errors
    /// If another writer owns the spec, retry after that operation finishes.
    pub fn try_acquire(root: &'a Path) -> Result<Self> {
        let guard = approval_file(root, |file| {
            file.try_lock().map_err(|err| match err {
                fs::TryLockError::WouldBlock => Error::unavailable(
                    "a spec change is in progress. Retry this workflow step when it finishes",
                )
                .into(),
                fs::TryLockError::Error(err) => filesystem(err),
            })
        })?;
        Ok(Self { root, _guard: guard })
    }

    /// Read the current spec or return `None` for a new project. External editors do not take this guard.
    ///
    /// # Errors
    /// If the spec is not a readable project file.
    pub fn current_spec(&self) -> Result<Option<String>> {
        existing(self.root)
    }

    /// Apply a workflow's reviewed text against its original baseline, or finish a retry.
    /// Existing pins are reused. Resolving a new module may require network access.
    ///
    /// # Errors
    /// Refuse a different baseline or any incomplete or unpinnable spec.
    pub fn apply(&self, cache: &Cache, run: i64, baseline: Option<&str>, text: &str) -> Result<()> {
        let before = self.current_spec()?;
        ensure!(
            before.as_deref() == Some(text) || before.as_deref() == baseline,
            Error::aborted("stopslop.spec changed since the interview. Review a new proposal.")
        );
        let prior = database::load::<Lock>(self.root)?;
        let lock = repin(cache, text, prior.as_ref())?;
        self.install(before.as_deref(), text, &lock, Some(run))
    }

    pub(crate) fn rewrite(&self, before: &str, text: &str) -> Result<()> {
        if before == text {
            return check_spec(self.root, Some(before));
        }
        Draft::replace(self.root, Some(before), text, None).map(drop)
    }

    pub(crate) fn install(
        &self,
        before: Option<&str>,
        text: &str,
        lock: &Lock,
        run: Option<i64>,
    ) -> Result<()> {
        ensure!(lock.spec() == Sha256::of(text.as_bytes()), NoLock::Changed.failure());
        if before == Some(text) {
            return database::store(self.root, lock, || check_spec(self.root, before));
        }
        let installed = Draft::replace(self.root, before, text, run)?;
        database::store(self.root, lock, || installed.verify_install()).map_err(|error| {
            match installed.restore(before, run) {
                Ok(()) => error.context("could not save the approved lock"),
                Err(rollback) => {
                    Error::from(error.context(format!("rollback failed: {rollback:#}")))
                        .context("could not save the lock or restore stopslop.spec")
                        .into()
                }
            }
        })
    }

    /// Reserve and sync the export before committing. A final rename can still fail after commit.
    pub(crate) fn export(&self, lock: &Lock, mode: Export) -> Result<()> {
        store::local::inspect(&self.root.join("stopslop"))?;
        let text = self.current_spec()?;
        ensure!(
            text.as_ref().is_some_and(|s| Sha256::of(s.as_bytes()) == lock.spec()),
            NoLock::Changed.failure()
        );
        let content = lock.to_string();
        let draft = Draft::write(self.root, Lock::FILE, &content, None)?;
        match mode {
            Export::Approve => database::store(self.root, lock, || {
                check_spec(self.root, text.as_deref())?;
                draft.verify()
            })?,
            Export::Existing => ensure!(
                database::load::<Lock>(self.root)?.as_ref() == Some(lock),
                Error::aborted("module pins changed before export")
            ),
        }
        check_spec(self.root, text.as_deref()).and_then(|()| draft.publish()).map(drop).map_err(|error| match mode {
            Export::Approve => Error::from(error).context("the database lock was saved but export failed. Fix the destination and review the current spec before rerunning `stopslop lock --export`").into(),
            Export::Existing => error,
        })
    }
}

/// Copy the approved pins to a checkout file without approving a new spec.
///
/// # Errors
/// If either the input text or approved pins have changed, or export fails.
pub fn export_lock(root: &Path, lock: &Lock) -> Result<()> {
    SpecWriter::acquire(root)?.export(lock, Export::Existing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use error::Kind;
    use spec::Spec;

    #[test]
    fn preserves_conflicting_files() -> Result<()> {
        let root = std::env::temp_dir().join(format!("workflow-apply-{}", std::process::id()));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("stopslop"))?;
        let file = root.join(Spec::FILE);
        let draft = file.with_extension("db.proposal.1.tmp");
        fs::write(&file, "new edit")?;
        let conflict = Draft::replace(&root, Some("original"), "proposal", Some(1)).unwrap_err();
        assert_eq!(Error::from(conflict).kind, Kind::Aborted);
        assert!(!draft.try_exists()?);
        fs::write(&draft, "other draft")?;
        let duplicate = Draft::replace(&root, Some("new edit"), "proposal", Some(1)).unwrap_err();
        assert_eq!(Error::from(duplicate).kind, Kind::AlreadyExists);
        assert_eq!(fs::read_to_string(draft)?, "other draft");
        assert_eq!(fs::read_to_string(file)?, "new edit");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
