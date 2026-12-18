//! Something declared, and what it is known by.

use graph::Kind;
use rusqlite::{
    Row,
    types::{FromSql, FromSqlResult, Type, ValueRef},
};
use sea_query::{DynIden, Expr, ExprTrait as _, Iden, IntoIden, Value};

use strum::VariantArray as _;

use super::{FileColumn, Line, Span};

/// Something declared: a file, a type, a function.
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
    /// Its first and last line.
    pub span: Span,
    /// The line it starts on with the comments and attributes right above it; its first where
    /// there are none.
    pub lead: Line,
    /// Whether it is test code.
    pub test: bool,
}

impl Declaration {
    /// How many columns of a row it is read from.
    pub(crate) const WIDTH: usize = 10;

    /// Where it is: its path, and its first line.
    #[must_use]
    pub fn place(&self) -> String {
        format!("{}:{}", self.path, self.span.first)
    }

    /// Whether it can be called: a function or a method.
    #[must_use]
    pub fn is_callable(&self) -> bool {
        self.kind.is_callable()
    }

    /// Whether `other` is in it.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        // Of two on the same lines, the one that comes later is in the other.
        self.id < other.id && self.path == other.path && self.span.holds(other.span)
    }

    /// The columns it is read from, of the tables that are called `declaration` and `file` in a query, as
    /// [`Declaration::read`] takes them.
    pub(crate) fn columns(
        declaration: impl IntoIden,
        file: impl IntoIden,
    ) -> [(DynIden, DynIden); Self::WIDTH] {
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
            of(DeclarationColumn::Lead),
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
            span: Span { first: row.get(at + 6)?, last: row.get(at + 7)? },
            test: row.get(at + 8)?,
            lead: row.get(at + 9)?,
        })
    }
}

/// What a declaration is known by until the code is read again: of two in a file, the one declared first is
/// the less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

impl FromSql for Id {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        u32::column_result(value).map(Self)
    }
}

impl From<Id> for Value {
    fn from(id: Id) -> Self {
        id.0.into()
    }
}

/// The kinds that `is` says, as a query writes them.
pub(crate) fn kinds(is: impl Fn(Kind) -> bool) -> impl Iterator<Item = &'static str> {
    Kind::VARIANTS.iter().copied().filter(move |kind| is(*kind)).map(<&str>::from)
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
    /// Where it starts with the comments and attributes right above it.
    Lead,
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
}
