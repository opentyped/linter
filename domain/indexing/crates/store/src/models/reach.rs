//! How far a change goes: what uses something, what uses that, and so on.

use std::ops::Deref;

use crate::Symbol;

/// Something it goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reached {
    /// By how many uses, the shortest way.
    pub depth: u32,
    /// What.
    pub symbol: Symbol,
}

/// All of it, the nearest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reach(pub Vec<Reached>);

impl Deref for Reach {
    type Target = [Reached];

    fn deref(&self) -> &[Reached] {
        &self.0
    }
}

/// How it is found.
pub mod db {
    use anyhow::Result;
    use graph::Kind;
    use rusqlite::Row;
    use sea_query::{
        Alias, CommonTableExpression, Expr, ExprTrait as _, Func, IntoIden as _, Order, Query,
        SelectStatement, UnionType, WithClause,
    };

    use super::{Reach, Reached};
    use crate::{
        Store, Symbol,
        models::symbol::db::{PARTS, other, parts},
        query::all,
        tables::{
            FileColumn as File, MentionColumn as Called, SymbolColumn as Symbols,
            UsedColumn as Used,
        },
    };

    /// What it starts from, in a query.
    const START: &str = "start";
    /// What it goes to, and by how many uses.
    const REACH: &str = "reach";
    const DEPTH: &str = "depth";

    fn at(table: &'static str, column: &'static str) -> Expr {
        Expr::col((Alias::new(table), Alias::new(column)))
    }

    fn id() -> Expr {
        at(REACH, "id")
    }

    /// What uses what is reached, `depth` from the start.
    fn used(depth: Expr) -> SelectStatement {
        Query::select()
            .column((Used::Table, Used::By))
            .expr(depth)
            .from(Used::Table)
            .inner_join(REACH, Expr::col((Used::Table, Used::Symbol)).eq(id()))
            .take()
    }

    /// What has what is reached as a part: a type its field, a function what is in it.
    fn around(depth: Expr) -> SelectStatement {
        let (outer, _) = other();
        let part = Expr::col((Symbols::Table, Symbols::Kind))
            .is_in([Kind::Field, Kind::EnumMember].map(<&str>::from));
        let inner = Expr::col((outer.clone(), Symbols::Kind.into_iden()))
            .is_in([Kind::Function, Kind::Method].map(<&str>::from));
        Query::select()
            .column((Symbols::Table, Symbols::Parent))
            .expr(depth)
            .from(Symbols::Table)
            .inner_join(REACH, Expr::col((Symbols::Table, Symbols::Id)).eq(id()))
            .join_as(
                sea_query::JoinType::InnerJoin,
                Symbols::Table,
                outer.clone(),
                Expr::col((outer, Symbols::Id.into_iden()))
                    .equals((Symbols::Table, Symbols::Parent)),
            )
            .and_where(part.or(inner))
            .take()
    }

    /// What calls something by the name of what is reached, on a value nobody says the type of.
    fn called() -> SelectStatement {
        let is = Expr::col((Symbols::Table, Symbols::Kind))
            .is_in([Kind::Function, Kind::Method].map(<&str>::from));
        let same = Expr::col((Called::Table, Called::Name)).equals((Symbols::Table, Symbols::Name));
        Query::select()
            .column((Called::Table, Called::By))
            .expr(Expr::val(0))
            .from(Symbols::Table)
            .inner_join(REACH, Expr::col((Symbols::Table, Symbols::Id)).eq(id()))
            .inner_join(Called::Table, same)
            .and_where(is)
            .and_where(Expr::col((Called::Table, Called::Called)).eq(true))
            .take()
    }

    fn table(
        name: &'static str,
        columns: &[&'static str],
        of: SelectStatement,
    ) -> CommonTableExpression {
        let mut table = CommonTableExpression::new();
        table.query(of).table_name(name).columns(columns.iter().copied().map(Alias::new));
        table
    }

    /// `one` and all that is in it.
    fn inside(one: &Symbol) -> SelectStatement {
        let below = Query::select()
            .column((Symbols::Table, Symbols::Id))
            .from(Symbols::Table)
            .inner_join(START, Expr::col((Symbols::Table, Symbols::Parent)).eq(at(START, "id")))
            .take();
        Query::select().expr(Expr::val(one.id)).union(UnionType::Distinct, below).take()
    }

    /// What uses `one`, or something in it, by `most` uses or fewer; only where that is certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn of(store: &Store, one: &Symbol, most: u32) -> Result<Reach> {
        let start = Query::select().column("id").expr(Expr::val(0)).from(START).take();
        let mut next = used(at(REACH, DEPTH).add(1));
        next.and_where(at(REACH, DEPTH).lt(most));
        let same = around(at(REACH, DEPTH));
        let mut reach = start;
        reach.union(UnionType::Distinct, next).union(UnionType::Distinct, same);
        let of_file = Expr::col((File::Table, File::Id)).equals((Symbols::Table, Symbols::File));
        let own = Query::select().column("id").from(START).take();
        let least = || Func::min(at(REACH, DEPTH));
        let found = Query::select()
            .columns(parts(&Symbols::Table.into_iden(), &File::Table.into_iden()))
            .expr(least())
            .from(REACH)
            .inner_join(Symbols::Table, Expr::col((Symbols::Table, Symbols::Id)).eq(id()))
            .inner_join(File::Table, of_file)
            .and_where(id().in_subquery(own).not())
            .group_by_col((Symbols::Table, Symbols::Id))
            .order_by_expr(least().into(), Order::Asc)
            .order_by((Symbols::Table, Symbols::Id), Order::Asc)
            .take();
        let with = WithClause::new()
            .recursive(true)
            .cte(table(START, &["id"], inside(one)))
            .cte(table(REACH, &["id", DEPTH], reach))
            .to_owned();
        let read =
            |row: &Row| Ok(Reached { symbol: Symbol::read(row, 0)?, depth: row.get(PARTS)? });
        store.read(|on| all(on, &with.query(found), read)).map(Reach)
    }

    /// The files with a test that uses something in the files at `paths`, by however many uses; or is
    /// one of them. Where calls `by_name` count, all that may: without, what is certain.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn tests(store: &Store, paths: &[String], by_name: bool) -> Result<Vec<String>> {
        let of_file = || Expr::col((File::Table, File::Id)).equals((Symbols::Table, Symbols::File));
        let these = || Expr::col((File::Table, File::Path)).is_in(paths.iter().map(String::as_str));
        let none = || Expr::val(0);
        let mut reach = Query::select()
            .column((Symbols::Table, Symbols::Id))
            .expr(none())
            .from(Symbols::Table)
            .inner_join(File::Table, of_file())
            .and_where(these())
            .take();
        // Who names a file, and not what in it.
        let whole = Query::select()
            .column((Used::Table, Used::By))
            .expr(none())
            .from(Used::Table)
            .inner_join(
                File::Table,
                Expr::col((File::Table, File::Id)).equals((Used::Table, Used::File)),
            )
            .and_where(these())
            .and_where(Expr::col((Used::Table, Used::Symbol)).is_null())
            .take();
        reach.union(UnionType::Distinct, whole);
        reach.union(UnionType::Distinct, used(none())).union(UnionType::Distinct, around(none()));
        if by_name {
            reach.union(UnionType::Distinct, called());
        }
        let test = Expr::col((Symbols::Table, Symbols::Test)).eq(true);
        let found = Query::select()
            .distinct()
            .column((File::Table, File::Path))
            .from(REACH)
            .inner_join(Symbols::Table, Expr::col((Symbols::Table, Symbols::Id)).eq(id()))
            .inner_join(File::Table, of_file())
            .and_where(test.or(Expr::col((File::Table, File::Test)).eq(true)))
            .order_by((File::Table, File::Path), Order::Asc)
            .take();
        let with =
            WithClause::new().recursive(true).cte(table(REACH, &["id", DEPTH], reach)).to_owned();
        store.read(|on| all(on, &with.query(found), |row| row.get(0)))
    }
}
