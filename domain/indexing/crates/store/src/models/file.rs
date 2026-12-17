//! A file of the project.

use std::ops::Deref;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// What it is known by until the code is read again.
    pub id: u32,
    /// From the root.
    pub path: String,
    /// What it is written in, when that is known.
    pub language: Option<String>,
    /// Whether it is test code.
    pub test: bool,
}

/// Several, by their paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files(pub Vec<File>);

impl Deref for Files {
    type Target = [File];

    fn deref(&self) -> &[File] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, Order, Query, extension::sqlite::SqliteBinOper};

    use super::{File, Files};
    use crate::{
        Store,
        query::{all, fill, run},
        tables::FileColumn as Column,
    };

    const ALL: [Column; 4] = [Column::Id, Column::Path, Column::Language, Column::Test];

    /// Whether a file is in `directory`, a path from the root, or is that: any is where it is empty.
    pub(crate) fn inside(directory: &str) -> Expr {
        let plain = directory.replace('[', "[[]").replace('*', "[*]").replace('?', "[?]");
        let below = if directory.is_empty() { "*".to_owned() } else { format!("{plain}/*") };
        let path = || Expr::col((Column::Table, Column::Path));
        path().binary(SqliteBinOper::Glob, below).or(path().eq(directory))
    }

    /// Those in `directory`, a path from the root: all of them where it is empty.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn under(store: &Store, directory: &str) -> Result<Files> {
        let query = Query::select()
            .columns(ALL)
            .from(Column::Table)
            .and_where(inside(directory))
            .order_by(Column::Path, Order::Asc)
            .take();
        let read = |row: &rusqlite::Row| {
            Ok(File {
                id: row.get(0)?,
                path: row.get(1)?,
                language: row.get(2)?,
                test: row.get(3)?,
            })
        };
        store.read(|on| all(on, &query, read)).map(Files)
    }

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps `files`.
    pub(crate) fn add(on: &Connection, files: Files) -> Result<()> {
        let row = |File { id, path, language, test }| {
            [id.into(), path.into(), language.into(), test.into()]
        };
        fill(on, Column::Table, ALL, files.0.into_iter().map(row))
    }
}
