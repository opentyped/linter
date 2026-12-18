//! A file of the code.

use rusqlite::Row;
use sea_query::Iden;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// From the root.
    pub path: String,
    /// What it is written in, when that is known.
    pub language: Option<String>,
    /// Whether it is a file of tests.
    pub test: bool,
}

impl File {
    /// The columns it is read from, as [`File::read`] takes them.
    pub(crate) const COLUMNS: [FileColumn; 3] =
        [FileColumn::Path, FileColumn::Language, FileColumn::Test];

    /// The one whose [`File::COLUMNS`] are `row`.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self { path: row.get(0)?, language: row.get(1)?, test: row.get(2)? })
    }
}

/// The table files are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "file"]
pub(crate) enum FileColumn {
    Table,
    /// What the declarations of the file name it by.
    Id,
    Path,
    Language,
    Test,
}
