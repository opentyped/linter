use rusqlite::Row;
use sea_query::Iden;

use super::{Declaration, Line, Target, declaration};

/// One declaration using something, on a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usage {
    /// What uses it.
    pub by: Declaration,
    /// On which line.
    pub line: Line,
    /// What is named, as it is written: `bank.save`.
    pub name: String,
    /// What that is.
    pub target: Target,
}

impl Usage {
    /// The one of `row`: the [`Declaration::columns`] of who uses, its line, name, package and library, then
    /// those of what it is of.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        let after = Declaration::WIDTH;
        let (package, library): (Option<String>, Option<String>) =
            (row.get(after + 2)?, row.get(after + 3)?);
        let of = after + 4;
        let target = match (row.get::<_, Option<declaration::Id>>(of)?, package, library) {
            (Some(_), ..) => Target::Declaration(Declaration::read(row, of)?),
            (None, Some(package), _) => Target::Package(package),
            (None, None, Some(library)) => Target::Library(library),
            (None, None, None) => Target::Unresolved,
        };
        Ok(Self {
            by: Declaration::read(row, 0)?,
            line: row.get(after)?,
            name: row.get(after + 1)?,
            target,
        })
    }
}

/// The table uses are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "usage"]
pub(crate) enum UsageColumn {
    Table,
    By,
    Line,
    Name,
    /// What it is of, when that is certain.
    Declaration,
    /// The file it is of, when it is of one.
    File,
    Package,
    Library,
}
