use rusqlite::Row;
use sea_query::Iden;

use super::{Declaration, Line};

/// A place where a name is written, and it is not known of what: it may be of anything of that name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// What it is in.
    pub by: Declaration,
    /// On which line.
    pub line: Line,
}

impl Mention {
    /// The one of `row`: the [`Declaration::columns`] of who writes it, then its line.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self { by: Declaration::read(row, 0)?, line: row.get(Declaration::WIDTH)? })
    }
}

/// The table mentions are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "mention"]
pub(crate) enum MentionColumn {
    Table,
    By,
    Line,
    Name,
    /// Whether it is called there.
    Called,
}
