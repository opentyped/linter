//! What somebody said of a place in the code. It stays when the code is read again.

use std::ops::Deref;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The file it is of.
    pub path: String,
    /// What in it, by its name and those of what it is in, as `Wallet.save`; empty for the file itself.
    pub symbol: String,
    /// Who said it: a person, an architect.
    pub author: String,
    /// What.
    pub text: String,
}

impl Note {
    /// What it is of: a path, and what in that file.
    #[must_use]
    pub fn at(&self) -> String {
        let Self { path, symbol, .. } = self;
        if symbol.is_empty() { path.clone() } else { format!("{path}:{symbol}") }
    }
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
    use sea_query::{Expr, ExprTrait as _, Func, Order, Query};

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

    /// Those that are so, by where they are of, the oldest first.
    fn get(store: &Store, is: Expr) -> Result<Notes> {
        let query = Query::select()
            .columns(ALL)
            .from(Column::Table)
            .and_where(is)
            .order_by(Column::Path, Order::Asc)
            .order_by(Column::Id, Order::Asc)
            .take();
        store.read(|on| all(on, &query, Note::read)).map(Notes)
    }

    /// All that was said, by where it is of.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn every(store: &Store) -> Result<Notes> {
        get(store, Expr::val(true))
    }

    /// All that `author` said, by where it is of.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn by(store: &Store, author: &str) -> Result<Notes> {
        get(store, Expr::col(Column::Author).eq(author))
    }

    /// The number of the last there is: what is said from now on has a higher one.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn last(store: &Store) -> Result<i64> {
        let query =
            Query::select().expr(Func::max(Expr::col(Column::Id))).from(Column::Table).take();
        let last = store.read(|on| all(on, &query, |row| row.get::<_, Option<i64>>(0)))?;
        Ok(last.into_iter().flatten().next().unwrap_or_default())
    }

    /// Forgets what `author` said up to the one with the number `last`: who looked again said it again.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn forget(store: &Store, author: &str, last: i64) -> Result<()> {
        let mut forget = Query::delete();
        forget
            .from_table(Column::Table)
            .and_where(Expr::col(Column::Author).eq(author))
            .and_where(Expr::col(Column::Id).lte(last));
        store.write(|on| run(on, &forget))
    }

    /// What was said of the file at `path` and of what is in it.
    ///
    /// # Errors
    ///
    /// When they cannot be read.
    pub fn of(store: &Store, path: &str) -> Result<Notes> {
        get(store, Expr::col(Column::Path).eq(path))
    }
}
