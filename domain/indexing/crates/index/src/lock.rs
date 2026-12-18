use std::fs::File;

use anyhow::Result;

use crate::storage::Storage;

/// The right to change the index where it is kept: one program has it at a time, and the others wait for it. It is
/// given up when dropped.
pub(crate) struct Lock {
    /// What is locked: the directory, as `SQLite` has locks of its own on the file.
    _directory: File,
}

impl Lock {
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
