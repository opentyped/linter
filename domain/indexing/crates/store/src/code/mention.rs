use rusqlite::Row;
use sea_query::{DynIden, Iden, IntoIden};

use position::Line;

use super::Declaration;
use crate::database::line;

/// A place where a name is written, and it is not known of what: it may be of anything of that name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    /// What it is in.
    pub by: Declaration,
    /// On which line.
    pub line: Line,
}

impl Mention {
    /// The columns it is read from, as [`Mention::read`] takes them: the [`Declaration::columns`] of who writes
    /// it, of the tables that are called `by` and `by_file` in a query, then its line.
    pub(crate) fn columns(by: impl IntoIden, by_file: impl IntoIden) -> Vec<(DynIden, DynIden)> {
        let line = (MentionColumn::Table.into_iden(), MentionColumn::Line.into_iden());
        Declaration::columns(by, by_file).into_iter().chain([line]).collect()
    }

    /// The one whose [`Mention::columns`] are `row`.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self { by: Declaration::read(row, 0)?, line: line(row, Declaration::WIDTH)? })
    }
}

/// The table mentions are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "code_mention"]
pub(crate) enum MentionColumn {
    Table,
    By,
    Line,
    Name,
    /// Whether it is called there.
    Called,
}
