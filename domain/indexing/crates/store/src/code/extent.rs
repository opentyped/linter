//! A declaration and all it holds, at any depth, as a query has them: a table of their ids.

use sea_query::{
    CommonTableExpression, Expr, ExprTrait as _, Iden, IntoColumnRef, Query, SelectStatement,
    UnionType, WithClause,
};

use super::{DeclarationColumn, Id};

/// That of one declaration.
pub(crate) struct Extent(Id);

impl Extent {
    /// The `with` of a query that asks for it: the table of its ids.
    pub(crate) fn with(&self) -> WithClause {
        let parent = Expr::col((DeclarationColumn::Table, DeclarationColumn::Parent));
        let below = Query::select()
            .column((DeclarationColumn::Table, DeclarationColumn::Id))
            .from(DeclarationColumn::Table)
            .inner_join(ExtentColumn::Table, parent.equals((ExtentColumn::Table, ExtentColumn::Id)))
            .take();
        let all = Query::select().expr(Expr::val(self.0)).union(UnionType::Distinct, below).take();
        let table = CommonTableExpression::new()
            .query(all)
            .column(ExtentColumn::Id)
            .table_name(ExtentColumn::Table)
            .to_owned();
        WithClause::new().recursive(true).cte(table).to_owned()
    }

    /// Its ids, in a query [`Extent::with`] it.
    pub(crate) fn ids() -> SelectStatement {
        Query::select().column(ExtentColumn::Id).from(ExtentColumn::Table).take()
    }

    /// Whether `column` holds one of its ids, in a query [`Extent::with`] it.
    pub(crate) fn has(column: impl IntoColumnRef) -> Expr {
        Expr::col(column).in_subquery(Self::ids())
    }
}

impl From<Id> for Extent {
    fn from(id: Id) -> Self {
        Self(id)
    }
}

/// The table of the ids, and its column.
#[derive(Clone, Copy, Iden)]
#[iden = "extent"]
enum ExtentColumn {
    Table,
    Id,
}
