//! The files of the code, as last read.

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Order, Query, extension::sqlite::SqliteBinOper};

use super::{File, FileColumn};
use crate::db::{Database, clear, fill, rows};

/// All of them.
pub struct Files<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Files<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

impl Files<'_> {
    /// Whether a file is in `directory`, a path from the root, or is that: any is where it is empty.
    pub(crate) fn inside(directory: &str) -> Expr {
        let plain = directory.replace('[', "[[]").replace('*', "[*]").replace('?', "[?]");
        let below = if directory.is_empty() { "*".to_owned() } else { format!("{plain}/*") };
        let path = || Expr::col((FileColumn::Table, FileColumn::Path));
        path().binary(SqliteBinOper::Glob, below).or(path().eq(directory))
    }

    /// Those in `directory`, a path from the root, by path: all of them where it is empty.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_under(&self, directory: &str) -> Result<Vec<File>> {
        let query = Query::select()
            .columns(File::COLUMNS)
            .from(FileColumn::Table)
            .and_where(Self::inside(directory))
            .order_by(FileColumn::Path, Order::Asc)
            .take();
        self.database.read(|on| rows(on, &query, File::read))
    }

    /// Has `files` be all there are.
    pub(crate) fn replace(on: &Connection, files: &[graph::File]) -> Result<()> {
        clear(on, FileColumn::Table)?;
        let row = |(id, file): (u32, &graph::File)| {
            let language = file.language.as_ref().map(|it| it.name());
            [id.into(), file.path.as_str().into(), language.into(), file.test.into()]
        };
        let columns = [FileColumn::Id, FileColumn::Path, FileColumn::Language, FileColumn::Test];
        fill(on, FileColumn::Table, columns, (0..).zip(files).map(row))
    }
}
