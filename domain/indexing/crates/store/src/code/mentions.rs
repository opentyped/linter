//! Where names are written, and it is not known of what, in the code as last read.

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Order, Query, SelectStatement};

use super::{CALLABLE, Declaration, DeclarationColumn, FileColumn, Mention, MentionColumn};
use crate::db::{Database, clear, fill, rows};

/// All of them.
pub struct Mentions<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Mentions<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

impl Mentions<'_> {
    /// Those that may be of `one`, by its name alone, by who: of what can be called, where it is called; and
    /// where it never is, wherever that name is written. None are of a file, which is named by its path.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_of(&self, one: &Declaration) -> Result<Vec<Mention>> {
        if one.kind == graph::Kind::File {
            return Ok(Vec::new());
        }
        let all = Self::named(one);
        if CALLABLE.contains(&one.kind) {
            let is_called = Expr::col((MentionColumn::Table, MentionColumn::Called)).eq(true);
            let called = self.find(&all.clone().and_where(is_called).take())?;
            if !called.is_empty() {
                return Ok(called);
            }
        }
        self.find(&all)
    }

    /// Those of the name of `one`, but by itself, by who.
    fn named(one: &Declaration) -> SelectStatement {
        let by = Expr::col((DeclarationColumn::Table, DeclarationColumn::Id))
            .equals((MentionColumn::Table, MentionColumn::By));
        Query::select()
            .columns(Declaration::columns(DeclarationColumn::Table, FileColumn::Table))
            .column((MentionColumn::Table, MentionColumn::Line))
            .from(MentionColumn::Table)
            .inner_join(DeclarationColumn::Table, by)
            .inner_join(FileColumn::Table, DeclarationColumn::in_file())
            .and_where(Expr::col((MentionColumn::Table, MentionColumn::Name)).eq(one.name.as_str()))
            .and_where(Expr::col((MentionColumn::Table, MentionColumn::By)).ne(one.id))
            .order_by((MentionColumn::Table, MentionColumn::By), Order::Asc)
            .take()
    }

    fn find(&self, query: &SelectStatement) -> Result<Vec<Mention>> {
        let read = |row: &rusqlite::Row| {
            Ok(Mention { by: Declaration::read(row, 0)?, line: row.get(Declaration::PARTS)? })
        };
        self.database.read(|on| rows(on, query, read))
    }

    /// Has `mentions` be all there are.
    pub(crate) fn replace(on: &Connection, mentions: &[graph::Mention]) -> Result<()> {
        clear(on, MentionColumn::Table)?;
        let row = |one: &graph::Mention| {
            let graph::Mention { from, line, name, called } = one;
            [(*from).into(), (*line).into(), name.as_str().into(), (*called).into()]
        };
        let columns =
            [MentionColumn::By, MentionColumn::Line, MentionColumn::Name, MentionColumn::Called];
        fill(on, MentionColumn::Table, columns, mentions.iter().map(row))
    }
}
