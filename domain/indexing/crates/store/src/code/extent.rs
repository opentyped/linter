//! A declaration and all it holds, at any depth, as a query has them: a table of their ids.

use sea_query::{
    Alias, CommonTableExpression, Expr, ExprTrait as _, IntoColumnRef, Query, SelectStatement,
    UnionType,
};

use super::{DeclarationColumn, Id};

/// That of one declaration.
pub(crate) struct Extent(Id);

impl Extent {
    /// What the table is called in a query.
    const NAME: &str = "extent";

    /// The table, for the `with` of a query.
    pub(crate) fn table(&self) -> CommonTableExpression {
        let name = || Alias::new(Self::NAME);
        let parent = Expr::col((DeclarationColumn::Table, DeclarationColumn::Parent));
        let below = Query::select()
            .column((DeclarationColumn::Table, DeclarationColumn::Id))
            .from(DeclarationColumn::Table)
            .inner_join(name(), parent.equals((name(), DeclarationColumn::Id)))
            .take();
        let all = Query::select().expr(Expr::val(self.0)).union(UnionType::Distinct, below).take();
        CommonTableExpression::new()
            .query(all)
            .column(DeclarationColumn::Id)
            .table_name(name())
            .to_owned()
    }

    /// The ids of the table.
    pub(crate) fn ids() -> SelectStatement {
        Query::select().column(DeclarationColumn::Id).from(Alias::new(Self::NAME)).take()
    }

    /// Whether `column` holds an id of the table.
    pub(crate) fn has(column: impl IntoColumnRef) -> Expr {
        Expr::col(column).in_subquery(Self::ids())
    }
}

impl From<Id> for Extent {
    fn from(id: Id) -> Self {
        Self(id)
    }
}
