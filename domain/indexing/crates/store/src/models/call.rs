//! A call on a value, when nobody says what that is: it may be of anything of that name.

use std::ops::Deref;

use crate::Symbol;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// What calls.
    pub by: Symbol,
    /// On which line.
    pub line: u32,
}

/// Several, in the order of the code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Calls(pub Vec<Call>);

impl Deref for Calls {
    type Target = [Call];

    fn deref(&self) -> &[Call] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use graph::{Graph, Kind, Unsure, Uses};
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, IntoIden as _, Order, Query};

    use super::{Call, Calls};
    use crate::{
        Store, Symbol,
        models::symbol::db::parts,
        query::{all, fill, run},
        tables::{CalledColumn as Column, FileColumn as File, SymbolColumn as Symbols},
    };

    /// What may call `one`, by its name alone: nothing for what is not called.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn maybe(store: &Store, one: &Symbol) -> Result<Calls> {
        if ![Kind::Function, Kind::Method].iter().any(|kind| kind.as_str() == one.kind) {
            return Ok(Calls::default());
        }
        let of_file = Expr::col((File::Table, File::Id)).equals((Symbols::Table, Symbols::File));
        let by = Expr::col((Symbols::Table, Symbols::Id)).equals((Column::Table, Column::By));
        let query = Query::select()
            .columns(parts(&Symbols::Table.into_iden(), &File::Table.into_iden()))
            .column((Column::Table, Column::Line))
            .from(Column::Table)
            .inner_join(Symbols::Table, by)
            .inner_join(File::Table, of_file)
            .and_where(Expr::col((Column::Table, Column::Name)).eq(one.name.as_str()))
            .and_where(Expr::col((Column::Table, Column::By)).ne(one.id))
            // Of one that calls it several times, the first.
            .group_by_col((Column::Table, Column::By))
            .order_by((Column::Table, Column::By), Order::Asc)
            .take();
        let read = |row: &rusqlite::Row| Ok(Call { by: Symbol::read(row, 0)?, line: row.get(8)? });
        store.read(|on| all(on, &query, read)).map(Calls)
    }

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps those in `graph`.
    pub(crate) fn add(on: &Connection, graph: &Graph) -> Result<()> {
        let calls = graph.files.iter().flat_map(|file| Uses(graph).unsure(file));
        let row = |Unsure { from, line, name }: Unsure| [from.into(), line.into(), name.into()];
        fill(on, Column::Table, [Column::By, Column::Line, Column::Name], calls.map(row))
    }
}
