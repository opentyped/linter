//! A use of something by a declaration, and what that is.

use position::Line;
use rusqlite::Row;
use sea_query::{DynIden, Iden, IntoIden};

use super::{Declaration, declaration};
use crate::database::line;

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
        let of = after + 4;
        // What is neither declared here nor in a package is in the library: a use of what is not known for certain
        // is never asked for.
        let target = match (row.get::<_, Option<declaration::Id>>(of)?, row.get(after + 2)?) {
            (Some(_), _) => Target::Declaration(Declaration::read(row, of)?),
            (None, Some(external)) => Target::External(external),
            (None, None) => Target::Library(row.get(after + 3)?),
        };
        Ok(Self {
            by: Declaration::read(row, 0)?,
            line: line(row, after)?,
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
}

/// The table uses are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "code_reference"]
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
