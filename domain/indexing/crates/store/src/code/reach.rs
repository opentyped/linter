//! How far a change goes: what uses something, what uses that, and so on.

use anyhow::Result;
use sea_query::{
    Alias, CommonTableExpression, Expr, ExprTrait as _, Func, IntoIden as _, JoinType, Order,
    Query, SelectStatement, UnionType, WithClause,
};

use super::{
    CALLABLE, Declaration, DeclarationColumn, Dependent, Extent, FileColumn, MEMBERS,
    MentionColumn, UsageColumn,
};
use crate::db::{Database, rows};

/// What the table of what is reached is called in a query, and its columns.
const REACHED: &str = "reached";
const ID: &str = "id";
const DEPTH: &str = "depth";

/// What is reached, over all the code as last read.
pub struct Reach<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Reach<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

/// A column of the table of what is reached.
fn reached(column: &'static str) -> Expr {
    Expr::col((Alias::new(REACHED), Alias::new(column)))
}

/// Whether a declaration is reached.
fn is_reached() -> Expr {
    Expr::col((DeclarationColumn::Table, DeclarationColumn::Id)).eq(reached(ID))
}

/// What uses what is reached.
fn used() -> SelectStatement {
    Query::select()
        .column((UsageColumn::Table, UsageColumn::By))
        .from(UsageColumn::Table)
        .inner_join(
            REACHED,
            Expr::col((UsageColumn::Table, UsageColumn::Declaration)).eq(reached(ID)),
        )
        .take()
}

/// What has what is reached as a part: a type its field, a function what is in it.
fn around() -> SelectStatement {
    let (holder, _) = DeclarationColumn::second();
    let holder_kind = Expr::col((holder.clone(), DeclarationColumn::Kind.into_iden()));
    let kind = Expr::col((DeclarationColumn::Table, DeclarationColumn::Kind));
    let is_member = kind.is_in(MEMBERS.map(graph::Kind::as_str));
    let in_callable = holder_kind.is_in(CALLABLE.map(graph::Kind::as_str));
    Query::select()
        .column((DeclarationColumn::Table, DeclarationColumn::Parent))
        .from(DeclarationColumn::Table)
        .inner_join(REACHED, is_reached())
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

/// What calls something by the name of what is reached, on a value nobody says the type of.
fn called() -> SelectStatement {
    let kind = Expr::col((DeclarationColumn::Table, DeclarationColumn::Kind));
    let same = Expr::col((MentionColumn::Table, MentionColumn::Name))
        .equals((DeclarationColumn::Table, DeclarationColumn::Name));
    Query::select()
        .column((MentionColumn::Table, MentionColumn::By))
        .from(DeclarationColumn::Table)
        .inner_join(REACHED, is_reached())
        .inner_join(MentionColumn::Table, same)
        .and_where(kind.is_in(CALLABLE.map(graph::Kind::as_str)))
        .and_where(Expr::col((MentionColumn::Table, MentionColumn::Called)).eq(true))
        .take()
}

/// The table of what is reached, as `of` finds it, with these `columns`.
fn table(of: SelectStatement, columns: &[&'static str]) -> CommonTableExpression {
    let mut table = CommonTableExpression::new();
    table.query(of).table_name(REACHED).columns(columns.iter().copied().map(Alias::new));
    table
}

/// Whether a declaration is in the file it is joined with.
fn of_file() -> Expr {
    Expr::col((FileColumn::Table, FileColumn::Id))
        .equals((DeclarationColumn::Table, DeclarationColumn::File))
}

impl Reach<'_> {
    /// What uses `one`, or something in it, by `most` uses or fewer, the nearest first; only where that is
    /// certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_dependents(&self, one: &Declaration, most: u32) -> Result<Vec<Dependent>> {
        let start = Extent::ids().expr(Expr::val(0)).take();
        let mut next = used().expr(reached(DEPTH).add(1)).take();
        next.and_where(reached(DEPTH).lt(most));
        let mut reach = start;
        reach
            .union(UnionType::Distinct, next)
            .union(UnionType::Distinct, around().expr(reached(DEPTH)).take());
        let least = || Func::min(reached(DEPTH));
        let found = Query::select()
            .columns(Declaration::columns(
                &DeclarationColumn::Table.into_iden(),
                &FileColumn::Table.into_iden(),
            ))
            .expr(least())
            .from(REACHED)
            .inner_join(DeclarationColumn::Table, is_reached())
            .inner_join(FileColumn::Table, of_file())
            .and_where(Extent::has((Alias::new(REACHED), Alias::new(ID))).not())
            .group_by_col((DeclarationColumn::Table, DeclarationColumn::Id))
            .order_by_expr(least().into(), Order::Asc)
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc)
            .take();
        let with = WithClause::new()
            .recursive(true)
            .cte(Extent::from(one.id).table())
            .cte(table(reach, &[ID, DEPTH]))
            .to_owned();
        let read = |row: &rusqlite::Row| {
            Ok(Dependent {
                declaration: Declaration::read(row, 0)?,
                depth: row.get(Declaration::PARTS)?,
            })
        };
        self.database.read(|on| rows(on, &with.query(found), read))
    }

    /// The files with a test that uses something in the files at `paths`, by however many uses, or is one of
    /// them; only where that is certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_tests(&self, paths: &[String]) -> Result<Vec<String>> {
        self.tests(Self::start(paths))
    }

    /// The files with a test that uses something in the files at `paths`, or is one of them, where also who
    /// calls a function or a method of them by its name alone uses it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_tests_calling(&self, paths: &[String]) -> Result<Vec<String>> {
        let mut start = Self::start(paths);
        start.union(UnionType::Distinct, called());
        self.tests(start)
    }

    /// Where the tests of the files at `paths` are looked for from: all that is in them, and who names one as a
    /// whole; and then what uses what is reached, and what holds it.
    fn start(paths: &[String]) -> SelectStatement {
        let these = || {
            Expr::col((FileColumn::Table, FileColumn::Path)).is_in(paths.iter().map(String::as_str))
        };
        let mut start = Query::select()
            .column((DeclarationColumn::Table, DeclarationColumn::Id))
            .from(DeclarationColumn::Table)
            .inner_join(FileColumn::Table, of_file())
            .and_where(these())
            .take();
        // Who names a file, and not what in it.
        let whole = Query::select()
            .column((UsageColumn::Table, UsageColumn::By))
            .from(UsageColumn::Table)
            .inner_join(
                FileColumn::Table,
                Expr::col((FileColumn::Table, FileColumn::Id))
                    .equals((UsageColumn::Table, UsageColumn::File)),
            )
            .and_where(these())
            .and_where(Expr::col((UsageColumn::Table, UsageColumn::Declaration)).is_null())
            .take();
        start.union(UnionType::Distinct, whole);
        start.union(UnionType::Distinct, used()).union(UnionType::Distinct, around());
        start
    }

    /// The files of tests among what `reach` finds, by path.
    fn tests(&self, reach: SelectStatement) -> Result<Vec<String>> {
        let test = Expr::col((DeclarationColumn::Table, DeclarationColumn::Test)).eq(true);
        let found = Query::select()
            .distinct()
            .column((FileColumn::Table, FileColumn::Path))
            .from(REACHED)
            .inner_join(DeclarationColumn::Table, is_reached())
            .inner_join(FileColumn::Table, of_file())
            .and_where(test.or(Expr::col((FileColumn::Table, FileColumn::Test)).eq(true)))
            .order_by((FileColumn::Table, FileColumn::Path), Order::Asc)
            .take();
        let with = WithClause::new().recursive(true).cte(table(reach, &[ID])).to_owned();
        self.database.read(|on| rows(on, &with.query(found), |row| row.get(0)))
    }
}
