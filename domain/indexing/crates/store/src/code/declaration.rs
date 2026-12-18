//! Something declared: a file, a type, a function.

use graph::Kind;
use rusqlite::{Row, types::Type};
use sea_query::{Alias, DynIden, Expr, ExprTrait as _, Iden, IntoIden};

use super::{FileColumn, Id, Span};

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// What it is known by until the code is read again.
    pub id: Id,
    /// The path of its file, from the root.
    pub path: String,
    /// What it is: a function, a class.
    pub kind: Kind,
    /// What it is called.
    pub name: String,
    /// Its name after those of all that hold it, the file left out: `Wallet.save`; a file's is empty.
    pub qualified: String,
    /// It in one line: what it takes and returns.
    pub signature: String,
    /// Its lines.
    pub lines: Span,
    /// Whether it is test code.
    pub test: bool,
}

impl Declaration {
    /// How many columns of a row it is read from.
    pub(crate) const PARTS: usize = 9;

    /// Where it is: its path, and its first line.
    #[must_use]
    pub fn place(&self) -> String {
        format!("{}:{}", self.path, self.lines.first)
    }

    /// Whether `other` is in it.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        // Of two on the same lines, the one that comes later is in the other.
        self.id < other.id && self.path == other.path && self.lines.around(other.lines)
    }

    /// The columns it is read from, of the tables that are called `declaration` and `file` in a query, as
    /// [`Declaration::read`] takes them.
    pub(crate) fn columns(
        declaration: impl IntoIden,
        file: impl IntoIden,
    ) -> [(DynIden, DynIden); Self::PARTS] {
        let declaration = declaration.into_iden();
        let of = |column: DeclarationColumn| (declaration.clone(), column.into_iden());
        [
            of(DeclarationColumn::Id),
            (file.into_iden(), FileColumn::Path.into_iden()),
            of(DeclarationColumn::Kind),
            of(DeclarationColumn::Name),
            of(DeclarationColumn::Qualified),
            of(DeclarationColumn::Signature),
            of(DeclarationColumn::First),
            of(DeclarationColumn::Last),
            of(DeclarationColumn::Test),
        ]
    }

    /// The one whose [`Declaration::columns`] start at `at` in `row`.
    pub(crate) fn read(row: &Row, at: usize) -> rusqlite::Result<Self> {
        let kind: String = row.get(at + 2)?;
        let wrong =
            |error| rusqlite::Error::FromSqlConversionFailure(at + 2, Type::Text, Box::new(error));
        Ok(Self {
            id: row.get(at)?,
            path: row.get(at + 1)?,
            kind: kind.parse().map_err(wrong)?,
            name: row.get(at + 3)?,
            qualified: row.get(at + 4)?,
            signature: row.get(at + 5)?,
            lines: Span { first: row.get(at + 6)?, last: row.get(at + 7)? },
            test: row.get(at + 8)?,
        })
    }
}

/// The table declarations are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "declaration"]
pub(crate) enum DeclarationColumn {
    Table,
    Id,
    File,
    /// What holds it: none for a file.
    Parent,
    Kind,
    Name,
    /// The name in small letters: `SQLite` knows those of English alone.
    Lowercase,
    Qualified,
    Signature,
    First,
    Last,
    Test,
    /// Whether it is there as what holds it implements something, and is asked for by that.
    Implementing,
    /// What its text is known by.
    Digest,
}

impl DeclarationColumn {
    /// Whether a declaration is in the file it is joined with.
    pub(crate) fn in_file() -> Expr {
        Expr::col((FileColumn::Table, FileColumn::Id)).equals((Self::Table, Self::File))
    }

    /// What a second declaration is called in a query that has one already, and its file.
    pub(crate) fn second() -> (DynIden, DynIden) {
        (Alias::new("second_declaration").into_iden(), Alias::new("second_file").into_iden())
    }
}
