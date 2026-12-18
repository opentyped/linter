//! A use of something by a declaration, and what that is.

use rusqlite::Row;
use sea_query::{DynIden, Iden, IntoIden};

use super::{Declaration, Line, declaration};

/// A use of something by a declaration, on a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// What uses it.
    pub by: Declaration,
    /// On which line.
    pub line: Line,
    /// What is named, as it is written: `bank.save`.
    pub name: String,
    /// What that is.
    pub target: Target,
}

impl Reference {
    /// The columns it is read from, as [`Reference::read`] takes them: the [`Declaration::columns`] of who uses,
    /// of the tables that are called `by` and `by_file` in a query, its line, name, external package and
    /// library, then those of what it is of, of the tables that are called `target` and `target_file`.
    pub(crate) fn columns(
        (by, by_file): (impl IntoIden, impl IntoIden),
        (target, target_file): (impl IntoIden, impl IntoIden),
    ) -> Vec<(DynIden, DynIden)> {
        let own = [
            ReferenceColumn::Line,
            ReferenceColumn::Name,
            ReferenceColumn::External,
            ReferenceColumn::Library,
        ];
        let own = own.map(|column| (ReferenceColumn::Table.into_iden(), column.into_iden()));
        let target = Declaration::columns(target, target_file);
        Declaration::columns(by, by_file).into_iter().chain(own).chain(target).collect()
    }

    /// The one whose [`Reference::columns`] are `row`.
    pub(crate) fn read(row: &Row) -> rusqlite::Result<Self> {
        let after = Declaration::WIDTH;
        let (external, library): (Option<String>, Option<String>) =
            (row.get(after + 2)?, row.get(after + 3)?);
        let of = after + 4;
        let target = match (row.get::<_, Option<declaration::Id>>(of)?, external, library) {
            (Some(_), ..) => Target::Declaration(Declaration::read(row, of)?),
            (None, Some(external), _) => Target::External(external),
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

/// What a use is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Something declared here.
    Declaration(Declaration),
    /// In a package from outside the project that its manifest names: `requests`.
    External(String),
    /// The language's own library: `std`.
    Library(String),
    /// One of several, a file but not what in it, or unknown: nobody asks which.
    Unresolved,
}

/// The table uses are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "reference"]
pub(crate) enum ReferenceColumn {
    Table,
    By,
    Line,
    Name,
    /// What it is of, when that is certain.
    Declaration,
    /// The file it is of, when it is of one.
    File,
    /// The package from outside the project it is in, when it is in one.
    External,
    Library,
}
