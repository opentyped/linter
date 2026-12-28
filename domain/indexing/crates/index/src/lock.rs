use std::fs::File;

use anyhow::Result;

use crate::storage::Storage;

/// A rebuild needs exclusive access. Answers share the current declaration IDs.
pub(crate) struct Lock {
    /// What is locked: the directory, as `SQLite` has locks of its own on the file.
    _directory: File,
}

impl Lock {
    pub(crate) fn read(storage: &Storage) -> Result<Self> {
        let directory = File::open(storage.directory())?;
        directory.lock_shared()?;
        Ok(Self { _directory: directory })
    }

    /// Waits until no other program changes the index kept in `storage`, and has none do so until this is dropped.
    ///
    /// # Errors
    ///
    /// When the directory cannot be opened.
    pub(crate) fn take(storage: &Storage) -> Result<Self> {
        let directory = File::open(storage.directory())?;
        directory.lock()?;
        Ok(Self { _directory: directory })
    }
}

#[cfg(test)]
mod tests {
    use super::{File, Lock, Result, Storage};
    use std::fs::{TryLockError, create_dir_all, remove_dir};

    #[test]
    fn readers_share_a_generation_until_the_last_answer_finishes() -> Result<()> {
        let path = std::env::temp_dir().join(format!("stopslop-readers-{}", std::process::id()));
        create_dir_all(&path)?;
        let storage = Storage::Cache(path.clone());
        let first = Lock::read(&storage)?;
        let second = File::open(&path)?;
        second.try_lock_shared()?;
        let writer = File::open(&path)?;
        assert!(matches!(writer.try_lock(), Err(TryLockError::WouldBlock)));
        drop(second);
        assert!(matches!(writer.try_lock(), Err(TryLockError::WouldBlock)));
        drop(first);
        writer.try_lock()?;
        drop(writer);
        remove_dir(path)?;
        Ok(())
    }
}
