use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Order, Query};

use super::{Directory, File, FileColumn};
use crate::database::{Database, clear, fill, row, rows};

/// The files of the code, as last read.
pub struct Files<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Files<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

impl Files<'_> {
    /// Check the exact repository-relative path in the saved index. Directory prefixes
    /// do not match. This reads the snapshot even if the file has since disappeared.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn contains(&self, path: &str) -> Result<bool> {
        let file = Query::select()
            .expr(Expr::val(1))
            .from(FileColumn::Table)
            .and_where(Expr::col(FileColumn::Path).eq(path))
            .take();
        let query = Query::select().expr(Expr::exists(file)).take();
        self.database.read(|on| row(on, &query, |row| row.get(0)))
    }

    /// Those in `directory`, by path.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_under(&self, directory: &Directory) -> Result<Vec<File>> {
        let query = Query::select()
            .columns(File::COLUMNS)
            .from(FileColumn::Table)
            .and_where(directory.has((FileColumn::Table, FileColumn::Path)))
            .order_by(FileColumn::Path, Order::Asc)
            .take();
        self.database.read(|on| rows(on, &query, File::read))
    }

    /// Has `files` be all there are.
    pub(crate) fn replace(on: &Connection, files: &[graph::File]) -> Result<()> {
        clear(on, FileColumn::Table)?;
        let row = |(id, file): (u32, &graph::File)| {
            let language = file.language.as_ref().map(|it| it.definition.name.as_str());
            [id.into(), file.path.as_str().into(), language.into(), file.test.into()]
        };
        let columns = [FileColumn::Id, FileColumn::Path, FileColumn::Language, FileColumn::Test];
        fill(on, FileColumn::Table, columns, (0..).zip(files).map(row))
    }
}
