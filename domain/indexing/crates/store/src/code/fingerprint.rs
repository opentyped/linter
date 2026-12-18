use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Iden, Query};

use crate::database::{rows, run};

/// Which state of the code was read, as who read it tells it: where it differs, the code is read again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// Whether the code kept is of it.
    pub(crate) fn is_kept(&self, on: &Connection) -> Result<bool> {
        let query = Query::select()
            .expr(Expr::val(1))
            .from(FingerprintColumn::Table)
            .and_where(Expr::col(FingerprintColumn::Text).eq(self.0.as_str()))
            .take();
        Ok(!rows(on, &query, |_| Ok(()))?.is_empty())
    }

    /// Has the code kept be of it, and of no other.
    pub(crate) fn keep(&self, on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(FingerprintColumn::Table))?;
        let mut keep = Query::insert();
        keep.into_table(FingerprintColumn::Table)
            .columns([FingerprintColumn::Text])
            .values([self.0.as_str().into()])?;
        run(on, &keep)
    }
}

impl From<String> for Fingerprint {
    fn from(text: String) -> Self {
        Self(text)
    }
}

/// The table it is kept in, in one row, and its column.
#[derive(Clone, Copy, Iden)]
#[iden = "fingerprint"]
enum FingerprintColumn {
    Table,
    Text,
}
