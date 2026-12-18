//! How far a change goes, and each declaration it goes to.

use anyhow::Result;
use graph::Kind;
use sea_query::{
    Alias, CommonTableExpression, Expr, ExprTrait as _, Func, Iden, IntoIden as _, JoinType, Order,
    Query, SelectStatement, UnionType, WithClause,
};

use super::{
    Declaration, DeclarationColumn, FileColumn, MentionColumn, ReferenceColumn, declaration,
};
use crate::database::{Database, rows};

/// The table of what is reached, in a query, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "reached"]
enum ReachedColumn {
    Table,
    Id,
    /// By how many uses.
    Depth,
}

impl ReachedColumn {
    /// It, in an expression.
    fn expr(self) -> Expr {
        Expr::col((Self::Table, self))
    }
}

/// How far a change goes in the code as last read: what uses something, what uses that, and so on.
pub struct Reach<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Reach<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

/// What depends on a declaration, and by how many uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependent {
    /// What.
    pub declaration: Declaration,
    /// By how many uses, the shortest way.
    pub depth: u32,
}

impl Dependent {
    /// The one of `row`: the [`Declaration::columns`] of what depends, then by how many uses.
    fn read(row: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Self { declaration: Declaration::read(row, 0)?, depth: row.get(Declaration::WIDTH)? })
    }
}

/// Whether a declaration is reached.
fn is_reached() -> Expr {
    Expr::col((DeclarationColumn::Table, DeclarationColumn::Id)).eq(ReachedColumn::Id.expr())
}

/// Who uses what is reached.
fn users() -> SelectStatement {
    let target = Expr::col((ReferenceColumn::Table, ReferenceColumn::Declaration));
    Query::select()
        .column((ReferenceColumn::Table, ReferenceColumn::By))
        .from(ReferenceColumn::Table)
        .inner_join(ReachedColumn::Table, target.eq(ReachedColumn::Id.expr()))
        .take()
}

/// What holds what is reached as a part: a type its field, a function what is in it.
fn holders() -> SelectStatement {
    let holder = Alias::new("holder").into_iden();
    let holder_kind = Expr::col((holder.clone(), DeclarationColumn::Kind.into_iden()));
    let kind = Expr::col((DeclarationColumn::Table, DeclarationColumn::Kind));
    let is_member = kind.is_in(declaration::kinds(Kind::is_member));
    let in_callable = holder_kind.is_in(declaration::kinds(Kind::is_callable));
    Query::select()
        .column((DeclarationColumn::Table, DeclarationColumn::Parent))
        .from(DeclarationColumn::Table)
        .inner_join(ReachedColumn::Table, is_reached())
        .join_as(
            JoinType::InnerJoin,
            DeclarationColumn::Table,
            holder.clone(),
            Expr::col((holder, DeclarationColumn::Id.into_iden()))
                .equals((DeclarationColumn::Table, DeclarationColumn::Parent)),
        )
        .and_where(is_member.or(in_callable))
        .take()
}

/// Who mentions a function or a method that is reached: calls it by its name alone, on a value nobody says the
/// type of.
fn mentioners() -> SelectStatement {
    let kind = Expr::col((DeclarationColumn::Table, DeclarationColumn::Kind));
    let same = Expr::col((MentionColumn::Table, MentionColumn::Name))
        .equals((DeclarationColumn::Table, DeclarationColumn::Name));
    Query::select()
        .column((MentionColumn::Table, MentionColumn::By))
        .from(DeclarationColumn::Table)
        .inner_join(ReachedColumn::Table, is_reached())
        .inner_join(MentionColumn::Table, same)
        .and_where(kind.is_in(declaration::kinds(Kind::is_callable)))
        .and_where(Expr::col((MentionColumn::Table, MentionColumn::Called)).eq(true))
        .take()
}

/// The table of what is reached, as `of` finds it, with these `columns`.
fn table(of: SelectStatement, columns: &[ReachedColumn]) -> CommonTableExpression {
    let mut table = CommonTableExpression::new();
    table.query(of).table_name(ReachedColumn::Table).columns(columns.iter().copied());
    table
}

impl Reach<'_> {
    /// What uses `one`, or something in it, by `depth` uses or fewer, the nearest first; only where that is
    /// certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_dependents(&self, one: &Declaration, depth: u32) -> Result<Vec<Dependent>> {
        let start = declaration::Subtree::ids().expr(Expr::val(0)).take();
        let mut next = users().expr(ReachedColumn::Depth.expr().add(1)).take();
        next.and_where(ReachedColumn::Depth.expr().lt(depth));
        let mut reach = start;
        reach
            .union(UnionType::Distinct, next)
            .union(UnionType::Distinct, holders().expr(ReachedColumn::Depth.expr()).take());
        let least = || Func::min(ReachedColumn::Depth.expr());
        let found = Query::select()
            .columns(Declaration::columns(DeclarationColumn::Table, FileColumn::Table))
            .expr(least())
            .from(ReachedColumn::Table)
            .inner_join(DeclarationColumn::Table, is_reached())
            .inner_join(FileColumn::Table, DeclarationColumn::in_file())
            .and_where(declaration::Subtree::has((ReachedColumn::Table, ReachedColumn::Id)).not())
            .group_by_col((DeclarationColumn::Table, DeclarationColumn::Id))
            .order_by_expr(least().into(), Order::Asc)
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc)
            .take();
        let with = declaration::Subtree::from(one.id)
            .with()
            .cte(table(reach, &[ReachedColumn::Id, ReachedColumn::Depth]))
            .to_owned();
        self.database.read(|on| rows(on, &with.query(found), Dependent::read))
    }

    /// The files with a test that uses something in the files at `paths`, by however many uses, or is one of
    /// them; only where that is certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_tests(&self, paths: &[String]) -> Result<Vec<String>> {
        self.tests(Self::reached_from(paths))
    }

    /// The files with a test that uses something in the files at `paths`, by however many uses, or is one of
    /// them; where also who mentions a function or a method, calling it by its name alone, uses it, so that these
    /// are more.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_tests_mentioning(&self, paths: &[String]) -> Result<Vec<String>> {
        let mut reached = Self::reached_from(paths);
        reached.union(UnionType::Distinct, mentioners());
        self.tests(reached)
    }

    /// What is reached from the files at `paths`: all that is in them, who names one as a whole, and then who
    /// uses what is reached, and what holds it.
    fn reached_from(paths: &[String]) -> SelectStatement {
        let these = || {
            Expr::col((FileColumn::Table, FileColumn::Path)).is_in(paths.iter().map(String::as_str))
        };
        let mut reached = Query::select()
            .column((DeclarationColumn::Table, DeclarationColumn::Id))
            .from(DeclarationColumn::Table)
            .inner_join(FileColumn::Table, DeclarationColumn::in_file())
            .and_where(these())
            .take();
        // Who names a file, and not what in it.
        let whole = Query::select()
            .column((ReferenceColumn::Table, ReferenceColumn::By))
            .from(ReferenceColumn::Table)
            .inner_join(
                FileColumn::Table,
                Expr::col((FileColumn::Table, FileColumn::Id))
                    .equals((ReferenceColumn::Table, ReferenceColumn::File)),
            )
            .and_where(these())
            .and_where(Expr::col((ReferenceColumn::Table, ReferenceColumn::Declaration)).is_null())
            .take();
        reached.union(UnionType::Distinct, whole);
        reached.union(UnionType::Distinct, users()).union(UnionType::Distinct, holders());
        reached
    }

    /// The files of tests among what `reach` finds, by path.
    fn tests(&self, reach: SelectStatement) -> Result<Vec<String>> {
        let test = Expr::col((DeclarationColumn::Table, DeclarationColumn::Test)).eq(true);
        let found = Query::select()
            .distinct()
            .column((FileColumn::Table, FileColumn::Path))
            .from(ReachedColumn::Table)
            .inner_join(DeclarationColumn::Table, is_reached())
            .inner_join(FileColumn::Table, DeclarationColumn::in_file())
            .and_where(test.or(Expr::col((FileColumn::Table, FileColumn::Test)).eq(true)))
            .order_by((FileColumn::Table, FileColumn::Path), Order::Asc)
            .take();
        let with =
            WithClause::new().recursive(true).cte(table(reach, &[ReachedColumn::Id])).to_owned();
        self.database.read(|on| rows(on, &with.query(found), |row| row.get(0)))
    }
}
