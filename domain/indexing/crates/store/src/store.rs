use std::path::Path;

use anyhow::Result;
use rusqlite::Connection;

use crate::{
    db::Database,
    models::origin::{self, Origin},
};

/// One, open.
pub struct Store {
    database: Database,
}

impl Store {
    /// What it is called, in the directory it is kept in.
    pub const FILE: &str = "arch.db";

    /// Opens the one at `path`, made when it is not there.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { database: Database::open(path)? })
    }

    /// Writes all of it, as it is now, to a new file at `path`: whoever else has it open.
    ///
    /// # Errors
    ///
    /// When there is one already, or it cannot be written.
    pub fn copy(&self, path: &Path) -> Result<()> {
        self.database.copy(path)
    }

    /// The code it was made from, as `stamp` says it was.
    pub(crate) fn code(stamp: &str) -> Origin {
        Origin { name: "code", value: stamp.to_owned() }
    }

    /// Whether it has what was read of the code as `stamp` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, stamp: &str) -> Result<bool> {
        self.read(|on| origin::db::holds(on, &Self::code(stamp)))
    }

    /// Has `change` made as a whole, or not at all.
    pub(crate) fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
        self.database.write(change)
    }

    /// What `ask` finds.
    pub(crate) fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        self.database.read(ask)
    }
}
