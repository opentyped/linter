//! What uses what in the code, as last read.

use anyhow::Result;
use graph::{Graph, Reference, Target};
use rusqlite::Connection;
use sea_query::{
    DynIden, Expr, ExprTrait as _, IntoIden as _, JoinType, Order, Query, SelectStatement,
    WithClause,
};

use super::{Declaration, DeclarationColumn, Extent, FileColumn, Usage, UsageColumn};
use crate::db::{Database, clear, fill, rows};

/// All of them.
pub struct Usages<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Usages<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

/// Every one, with who uses and what it is of, by who and then by line: what says the same twice on one line
/// says it once.
fn query() -> SelectStatement {
    let (target, file) = DeclarationColumn::second();
    let is =
        |table: &DynIden, column: DeclarationColumn| Expr::col((table.clone(), column.into_iden()));
    let by = DeclarationColumn::Table.into_iden();
    let usage = |column: UsageColumn| (UsageColumn::Table, column);
    Query::select()
        .columns(Declaration::columns(by.clone(), FileColumn::Table))
        .columns(
            [UsageColumn::Line, UsageColumn::Name, UsageColumn::Package, UsageColumn::Library]
                .map(usage),
        )
        .columns(Declaration::columns(target.clone(), file.clone()))
        .from(UsageColumn::Table)
        .inner_join(
            DeclarationColumn::Table,
            is(&by, DeclarationColumn::Id).equals(usage(UsageColumn::By)),
        )
        .inner_join(
            FileColumn::Table,
            is(&by, DeclarationColumn::File).equals((FileColumn::Table, FileColumn::Id)),
        )
        .join_as(
            JoinType::LeftJoin,
            DeclarationColumn::Table,
            target.clone(),
            is(&target, DeclarationColumn::Id).equals(usage(UsageColumn::Declaration)),
        )
        .join_as(
            JoinType::LeftJoin,
            FileColumn::Table,
            file.clone(),
            is(&target, DeclarationColumn::File).equals((file, FileColumn::Id.into_iden())),
        )
        .group_by_columns([UsageColumn::By, UsageColumn::Name, UsageColumn::Line].map(usage))
        .order_by(usage(UsageColumn::By), Order::Asc)
        .order_by(usage(UsageColumn::Line), Order::Asc)
        .take()
}

impl Usages<'_> {
    /// Those that `filter` leaves, where the extent is that of `of`.
    fn find(&self, of: &Declaration, filter: Expr) -> Result<Vec<Usage>> {
        let used = query().and_where(filter).take();
        let with = WithClause::new().recursive(true).cte(Extent::from(of.id).table()).to_owned();
        self.database.read(|on| rows(on, &with.query(used), Usage::read))
    }

    /// Where `one`, or something in it, is used from outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_of(&self, one: &Declaration) -> Result<Vec<Usage>> {
        let target = Extent::has((UsageColumn::Table, UsageColumn::Declaration));
        self.find(one, target.and(Extent::has((UsageColumn::Table, UsageColumn::By)).not()))
    }

    /// What `one`, or something in it, uses outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_by(&self, one: &Declaration) -> Result<Vec<Usage>> {
        let target = || (UsageColumn::Table, UsageColumn::Declaration);
        let outside = Expr::col(target()).is_null().or(Extent::has(target()).not());
        self.find(one, Extent::has((UsageColumn::Table, UsageColumn::By)).and(outside))
    }

    /// Has what uses what in `graph` be all there is.
    pub(crate) fn replace(on: &Connection, graph: &Graph) -> Result<()> {
        clear(on, UsageColumn::Table)?;
        let row = |one: &Reference| {
            let (file, package, library) = match &one.target {
                Target::File(file) => (Some(*file), None, None),
                Target::External(name) => (None, Some(name.as_str()), None),
                Target::Library(name) => (None, None, Some(name.as_str())),
                Target::Several(_) | Target::Unknown => (None, None, None),
            };
            let name = one.name.text.as_str();
            [
                one.from.into(),
                one.line.into(),
                name.into(),
                one.to.into(),
                file.into(),
                package.into(),
                library.into(),
            ]
        };
        let columns = [
            UsageColumn::By,
            UsageColumn::Line,
            UsageColumn::Name,
            UsageColumn::Declaration,
            UsageColumn::File,
            UsageColumn::Package,
            UsageColumn::Library,
        ];
        fill(on, UsageColumn::Table, columns, graph.references.iter().map(row))
    }
}
