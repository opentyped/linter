//! What was said of the code, by whom.

use anyhow::Result;
use sea_query::{Expr, ExprTrait as _, Order, Query};

use crate::{
    Directory, Note,
    db::{Database, rows, run},
    note::NoteColumn,
};

/// All of it.
pub struct Notes<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Notes<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

impl Notes<'_> {
    /// Keeps `note`, beside what others said there: what its author said there before, it says again.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn add(&self, note: &Note) -> Result<()> {
        let Note { path, qualified, author, text } = note;
        let mut before = Query::delete();
        before
            .from_table(NoteColumn::Table)
            .and_where(Expr::col(NoteColumn::Path).eq(path.as_str()))
            .and_where(Expr::col(NoteColumn::Qualified).eq(qualified.as_str()))
            .and_where(Expr::col(NoteColumn::Author).eq(author.as_str()));
        let mut add = Query::insert();
        add.into_table(NoteColumn::Table).columns(Note::COLUMNS);
        add.values([path, qualified, author, text].map(|it| it.as_str().into()))?;
        self.database.write(|on| {
            run(on, &before)?;
            run(on, &add)
        })
    }

    /// Those that are so, by the path they are of, then as noted.
    fn find(&self, is: Expr) -> Result<Vec<Note>> {
        let query = Query::select()
            .columns(Note::COLUMNS)
            .from(NoteColumn::Table)
            .and_where(is)
            .order_by(NoteColumn::Path, Order::Asc)
            .order_by(NoteColumn::Id, Order::Asc)
            .take();
        self.database.read(|on| rows(on, &query, Note::read))
    }

    /// All that was said of what is in `directory`, by the path it is of, then as noted.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn find_under(&self, directory: &Directory) -> Result<Vec<Note>> {
        self.find(directory.has(NoteColumn::Path))
    }

    /// All that `author` said, by the path it is of, then as noted.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn find_by_author(&self, author: &str) -> Result<Vec<Note>> {
        self.find(Expr::col(NoteColumn::Author).eq(author))
    }

    /// What was said of the file at `path` and of what is in it, as noted.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn find_in_file(&self, path: &str) -> Result<Vec<Note>> {
        self.find(Expr::col(NoteColumn::Path).eq(path))
    }

    /// Forgets what `author` said of the files at `paths`: who looks again says it again.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn forget(&self, author: &str, paths: &[String]) -> Result<()> {
        let mut forget = Query::delete();
        forget
            .from_table(NoteColumn::Table)
            .and_where(Expr::col(NoteColumn::Author).eq(author))
            .and_where(Expr::col(NoteColumn::Path).is_in(paths.iter().map(String::as_str)));
        self.database.write(|on| run(on, &forget))
    }
}
