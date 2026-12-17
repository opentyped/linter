//! What somebody said of a place in the code. It stays when the code is read again.

use std::ops::Deref;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The file it is of.
    pub path: String,
    /// What in it, by its name; empty for the file itself.
    pub symbol: String,
    /// Who said it: a person, an architect.
    pub author: String,
    /// What.
    pub text: String,
}

/// Several, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notes(pub Vec<Note>);

impl Deref for Notes {
    type Target = [Note];

    fn deref(&self) -> &[Note] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use rusqlite::Row;
    use sea_query::{Expr, ExprTrait as _, Order, Query};

    use super::{Note, Notes};
    use crate::{
        Store,
        query::{all, run},
        tables::NoteColumn as Column,
    };

    const ALL: [Column; 4] = [Column::Path, Column::Symbol, Column::Author, Column::Text];

    impl Note {
        fn read(row: &Row) -> rusqlite::Result<Self> {
            let (path, symbol) = (row.get(0)?, row.get(1)?);
            Ok(Self { path, symbol, author: row.get(2)?, text: row.get(3)? })
        }
    }

    /// Keeps `note`, beside what others said there.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn add(store: &Store, note: &Note) -> Result<()> {
        let Note { path, symbol, author, text } = note;
        let mut add = Query::insert();
        add.into_table(Column::Table).columns(ALL);
        add.values([path, symbol, author, text].map(|it| it.as_str().into()))?;
        store.write(|on| run(on, &add))
    }

    /// All that `author` said, by where it is of.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn by(store: &Store, author: &str) -> Result<Notes> {
        let query = Query::select()
            .columns(ALL)
            .from(Column::Table)
            .and_where(Expr::col(Column::Author).eq(author))
            .order_by(Column::Path, Order::Asc)
            .order_by(Column::Id, Order::Asc)
            .take();
        store.read(|on| all(on, &query, Note::read)).map(Notes)
    }

    /// Forgets what `author` said: who looks again says it again.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn forget(store: &Store, author: &str) -> Result<()> {
        let mut forget = Query::delete();
        forget.from_table(Column::Table).and_where(Expr::col(Column::Author).eq(author));
        store.write(|on| run(on, &forget))
    }

    /// What was said of the file at `path` and of what is in it.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn of(store: &Store, path: &str) -> Result<Notes> {
        let query = Query::select()
            .columns(ALL)
            .from(Column::Table)
            .and_where(Expr::col(Column::Path).eq(path))
            .order_by(Column::Id, Order::Asc)
            .take();
        store.read(|on| all(on, &query, Note::read)).map(Notes)
    }
}
