//! A writer holds the project guard from the first decision about pins through publication.
use std::{fs, path::Path};

use anyhow::{Result, ensure};
use error::Error;
use hash::Sha256;
use same_file::Handle;
use spec::Lock;

use crate::{
    draft::Draft,
    errors::NoLock,
    files::{check_spec, filesystem, identity, single_link},
    storage,
};

/// Exclusive access to the project spec and its pins.
pub struct SpecWriter<'a> {
    root: &'a Path,
    _guard: Handle,
}

impl<'a> SpecWriter<'a> {
    /// Wait for any earlier change to the same project.
    ///
    /// # Errors
    /// If the guard is linked, inaccessible or cannot be locked.
    pub fn acquire(root: &'a Path) -> Result<Self> {
        Self::lock(root, |file| file.lock().map_err(filesystem))
    }

    /// Take the spec guard without waiting for another writer.
    ///
    /// # Errors
    /// If another writer owns the spec, retry after that operation finishes.
    pub fn try_acquire(root: &'a Path) -> Result<Self> {
        Self::lock(root, |file| {
            file.try_lock().map_err(|err| match err {
                fs::TryLockError::WouldBlock => {
                    Error::unavailable("a spec change is in progress. Retry when it finishes")
                        .into()
                }
                fs::TryLockError::Error(err) => filesystem(err),
            })
        })
    }

    fn lock(root: &'a Path, lock: impl FnOnce(&fs::File) -> Result<()>) -> Result<Self> {
        let directory = store::local::runtime(root)?;
        let path = directory.join(store::local::APPLY_LOCK);
        ensure!(
            !directory.is_symlink() && !path.is_symlink(),
            Error::permission_denied("refusing a symlinked approval lock")
        );
        let file = fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
            .map_err(filesystem)?;
        let opened = file.metadata().map_err(filesystem)?;
        ensure!(
            opened.is_file() && single_link(&opened),
            Error::permission_denied("expected a regular approval lock without links")
        );
        let guard = Handle::from_file(file).map_err(filesystem)?;
        lock(guard.as_file())?;
        // The path can change while waiting for the previous writer.
        ensure!(
            !directory.is_symlink() && identity(&path, &guard).is_some(),
            Error::aborted("approval lock changed during acquisition")
        );
        Ok(Self { root, _guard: guard })
    }

    pub(crate) fn rewrite(&self, before: &str, text: &str) -> Result<()> {
        if before == text {
            return check_spec(self.root, Some(before));
        }
        Draft::replace(self.root, Some(before), text).map(drop)
    }

    pub(crate) fn install(&self, before: Option<&str>, text: &str, lock: &Lock) -> Result<()> {
        ensure!(lock.spec() == Sha256::of(text.as_bytes()), NoLock::Changed.failure());
        if before == Some(text) {
            return storage::store(self.root, lock, || check_spec(self.root, before));
        }
        let installed = Draft::replace(self.root, before, text)?;
        storage::store(self.root, lock, || installed.verify_install()).map_err(|error| {
            match installed.restore(before) {
                Ok(()) => error.context("could not save the approved lock"),
                Err(rollback) => {
                    Error::from(error.context(format!("rollback failed: {rollback:#}")))
                        .context("could not save the lock or restore stopslop.spec")
                        .into()
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use error::Kind;
    use spec::Spec;

    #[test]
    fn preserves_conflicting_files() -> Result<()> {
        let root = std::env::temp_dir().join(format!("spec-replace-{}", std::process::id()));
        fs::create_dir(&root)?;
        let local = store::local::runtime(&root)?;
        let file = root.join(Spec::FILE);
        let draft = local.join("stopslop.spec.tmp");
        fs::write(&file, "new edit")?;
        let conflict = Draft::replace(&root, Some("original"), "proposal").unwrap_err();
        assert_eq!(Error::from(conflict).kind, Kind::Aborted);
        assert!(!draft.try_exists()?);
        fs::write(&draft, "other draft")?;
        let duplicate = Draft::replace(&root, Some("new edit"), "proposal").unwrap_err();
        assert_eq!(Error::from(duplicate).kind, Kind::AlreadyExists);
        assert_eq!(fs::read_to_string(draft)?, "other draft");
        assert_eq!(fs::read_to_string(file)?, "new edit");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
