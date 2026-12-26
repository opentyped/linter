//! Something declared, what it is known by, and it with all it holds.

use graph::Kind;
use position::Lines;
use rusqlite::{
    Row,
    types::{FromSql, FromSqlResult, Type, ValueRef},
};
use sea_query::{
    CommonTableExpression, DynIden, Expr, ExprTrait as _, Iden, IntoColumnRef, IntoIden, Query,
    SelectStatement, UnionType, Value, WithClause,
};
use strum::VariantArray as _;

use super::FileColumn;
use crate::database::line;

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
    /// Its own lines, from where it starts to where it ends.
    pub body: Lines,
    /// Its lines with what leads it: from its comments and attributes right above it to its end.
    pub lines: Lines,
    /// Whether it is test code.
    pub test: bool,
}

impl Declaration {
    /// How many columns of a row it is read from.
    pub(crate) const WIDTH: usize = 10;

    /// Where it is: its path, and its first line.
    #[must_use]
    pub fn place(&self) -> String {
        format!("{}:{}", self.path, self.body.first)
    }

    /// Whether `other` is in it.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        // Of two on the same lines, the one that comes later is in the other.
        self.id < other.id && self.path == other.path && self.body.holds(other.body)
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
        let body = Lines { first: line(row, at + 6)?, last: line(row, at + 7)? };
        Ok(Self {
            id: row.get(at)?,
            path: row.get(at + 1)?,
            kind: kind.parse().map_err(wrong)?,
            name: row.get(at + 3)?,
            qualified: row.get(at + 4)?,
            signature: row.get(at + 5)?,
            body,
            test: row.get(at + 8)?,
            lines: Lines { first: line(row, at + 9)?, last: body.last },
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

/// Whether the declaration that `table` stands for in a query is of a kind that `is` says.
pub(crate) fn is_kind(table: impl IntoIden, is: impl Fn(Kind) -> bool) -> Expr {
    let kinds = Kind::VARIANTS.iter().copied().filter(|kind| is(*kind)).map(<&str>::from);
    Expr::col((table.into_iden(), DeclarationColumn::Kind.into_iden())).is_in(kinds)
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
    Entrypoint,
    /// What its text is known by.
    Digest,
}

impl DeclarationColumn {
    /// Whether a declaration is in the file it is joined with.
    pub(crate) fn in_file() -> Expr {
        Expr::col((FileColumn::Table, FileColumn::Id)).equals((Self::Table, Self::File))
    }
}

/// A declaration and all it holds, at any depth, as a query has them.
pub(crate) struct Subtree(Id);

impl Subtree {
    /// The `with` of a query that asks for it: the table of its ids.
    pub(crate) fn with(&self) -> WithClause {
        let parent = Expr::col((DeclarationColumn::Table, DeclarationColumn::Parent));
        let below = Query::select()
            .column((DeclarationColumn::Table, DeclarationColumn::Id))
            .from(DeclarationColumn::Table)
            .inner_join(
                SubtreeColumn::Table,
                parent.equals((SubtreeColumn::Table, SubtreeColumn::Id)),
            )
            .take();
        let all = Query::select().expr(Expr::val(self.0)).union(UnionType::Distinct, below).take();
        let table = CommonTableExpression::new()
            .query(all)
            .column(SubtreeColumn::Id)
            .table_name(SubtreeColumn::Table)
            .to_owned();
        WithClause::new().recursive(true).cte(table).to_owned()
    }

    /// Its ids, in a query [`Subtree::with`] it.
    pub(crate) fn ids() -> SelectStatement {
        Query::select().column(SubtreeColumn::Id).from(SubtreeColumn::Table).take()
    }

    /// Whether `column` holds one of its ids, in a query [`Subtree::with`] it.
    pub(crate) fn has(column: impl IntoColumnRef) -> Expr {
        Expr::col(column).in_subquery(Self::ids())
    }
}

impl From<Id> for Subtree {
    fn from(id: Id) -> Self {
        Self(id)
    }
}

/// The table of the ids, and its column.
#[derive(Clone, Copy, Iden)]
#[iden = "subtree"]
enum SubtreeColumn {
    Table,
    Id,
}
