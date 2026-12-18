use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Iden, Query};

use crate::database::{rows, run};

/// Which state of the code was read, in the words of who read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp<'a>(&'a str);

impl Stamp<'_> {
    /// Whether the code kept is of it.
    pub(crate) fn is_kept(&self, on: &Connection) -> Result<bool> {
        let query = Query::select()
            .expr(Expr::val(1))
            .from(StampColumn::Table)
            .and_where(Expr::col(StampColumn::Text).eq(self.0))
            .take();
        Ok(!rows(on, &query, |_| Ok(()))?.is_empty())
    }

    /// Has the code kept be of it, and of no other.
    pub(crate) fn keep(&self, on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(StampColumn::Table))?;
        let mut keep = Query::insert();
        keep.into_table(StampColumn::Table).columns([StampColumn::Text]).values([self.0.into()])?;
        run(on, &keep)
    }
}

impl<'a> From<&'a str> for Stamp<'a> {
    fn from(text: &'a str) -> Self {
        Self(text)
    }
}

/// The table it is kept in, in one row, and its column.
#[derive(Clone, Copy, Iden)]
#[iden = "stamp"]
enum StampColumn {
    Table,
    Text,
}
