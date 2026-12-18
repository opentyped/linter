use sea_query::{
    CommonTableExpression, Expr, ExprTrait as _, Iden, IntoColumnRef, Query, SelectStatement,
    UnionType, WithClause,
};

use super::{DeclarationColumn, declaration};

/// A declaration and all it holds, at any depth, as a query has them.
pub(crate) struct Subtree(declaration::Id);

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

impl From<declaration::Id> for Subtree {
    fn from(id: declaration::Id) -> Self {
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
