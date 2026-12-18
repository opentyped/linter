//! A place where a name is written, and it is not known of what: it may be of anything of that name.

use std::ops::Deref;

use crate::Symbol;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// What it is in.
    pub by: Symbol,
    /// On which line.
    pub line: u32,
}

/// Several, in the order of the code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mentions(pub Vec<Mention>);

impl Deref for Mentions {
    type Target = [Mention];

    fn deref(&self) -> &[Mention] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use graph::Kind;
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, IntoIden as _, Order, Query};

    use super::{Mention, Mentions};
    use crate::{
        Store, Symbol,
        models::symbol::db::{PARTS, parts},
        query::{all, fill, run},
        tables::{FileColumn as File, MentionColumn as Column, SymbolColumn as Symbols},
    };

    /// What may be `one`, by its name alone. Of what can be called, where it is called; and where it never is,
    /// wherever that name is written: nothing means that it is nowhere.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn maybe(store: &Store, one: &Symbol) -> Result<Mentions> {
        if one.kind == <&str>::from(Kind::File) {
            return Ok(Mentions::default());
        }
        let callable =
            [Kind::Function, Kind::Method].iter().any(|kind| <&str>::from(kind) == one.kind);
        let called = if callable { get(store, one, true)? } else { Mentions::default() };
        if called.is_empty() { get(store, one, false) } else { Ok(called) }
    }

    /// Those of the name of `one`; only where that is `called`, or all.
    fn get(store: &Store, one: &Symbol, called: bool) -> Result<Mentions> {
        let of_file = Expr::col((File::Table, File::Id)).equals((Symbols::Table, Symbols::File));
        let by = Expr::col((Symbols::Table, Symbols::Id)).equals((Column::Table, Column::By));
        let mut query = Query::select()
            .columns(parts(&Symbols::Table.into_iden(), &File::Table.into_iden()))
            .column((Column::Table, Column::Line))
            .from(Column::Table)
            .inner_join(Symbols::Table, by)
            .inner_join(File::Table, of_file)
            .and_where(Expr::col((Column::Table, Column::Name)).eq(one.name.as_str()))
            .and_where(Expr::col((Column::Table, Column::By)).ne(one.id))
            .order_by((Column::Table, Column::By), Order::Asc)
            .take();
        if called {
            query.and_where(Expr::col((Column::Table, Column::Called)).eq(true));
        }
        let read =
            |row: &rusqlite::Row| Ok(Mention { by: Symbol::read(row, 0)?, line: row.get(PARTS)? });
        store.read(|on| all(on, &query, read)).map(Mentions)
    }

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps `mentions`.
    pub(crate) fn add(on: &Connection, mentions: &[graph::Mention]) -> Result<()> {
        let row = |one: &graph::Mention| {
            let graph::Mention { from, line, name, called } = one;
            [(*from).into(), (*line).into(), name.as_str().into(), (*called).into()]
        };
        let columns = [Column::By, Column::Line, Column::Name, Column::Called];
        fill(on, Column::Table, columns, mentions.iter().map(row))
    }
}
