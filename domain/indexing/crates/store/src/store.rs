use std::path::Path;

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Query};

use crate::{
    code::{Declarations, Files, Mentions, Reach, Usages},
    db::{Database, rows, run},
    tables::StampColumn,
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

    /// Whether it has what was read of the code as `stamp` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, stamp: &str) -> Result<bool> {
        let query = Query::select()
            .expr(Expr::val(1))
            .from(StampColumn::Table)
            .and_where(Expr::col(StampColumn::Text).eq(stamp))
            .take();
        self.read(|on| Ok(!rows(on, &query, |_| Ok(()))?.is_empty()))
    }

    /// Has the code be of `stamp`, and of no other.
    pub(crate) fn stamp(on: &Connection, stamp: &str) -> Result<()> {
        run(on, Query::delete().from_table(StampColumn::Table))?;
        let mut keep = Query::insert();
        keep.into_table(StampColumn::Table).columns([StampColumn::Text]).values([stamp.into()])?;
        run(on, &keep)
    }

    /// The files of the code, as last read.
    #[must_use]
    pub fn files(&self) -> Files<'_> {
        Files::from(&self.database)
    }

    /// What is declared in the code, as last read.
    #[must_use]
    pub fn declarations(&self) -> Declarations<'_> {
        Declarations::from(&self.database)
    }

    /// What uses what in the code, as last read.
    #[must_use]
    pub fn usages(&self) -> Usages<'_> {
        Usages::from(&self.database)
    }

    /// Where names are written in the code, as last read, and it is not known of what.
    #[must_use]
    pub fn mentions(&self) -> Mentions<'_> {
        Mentions::from(&self.database)
    }

    /// How far a change goes, in the code as last read.
    #[must_use]
    pub fn reach(&self) -> Reach<'_> {
        Reach::from(&self.database)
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
