use anyhow::Result;
use graph::Reference;
use rusqlite::Connection;
use sea_query::{
    Alias, DynIden, Expr, ExprTrait as _, IntoIden as _, JoinType, Order, Query, SelectStatement,
};

use super::{Declaration, DeclarationColumn, FileColumn, Subtree, Usage, UsageColumn};
use crate::database::{Database, clear, fill, rows};

/// What uses what in the code, as last read.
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
    // What it is of is a second declaration in the query, with its file.
    let (target, file) = (Alias::new("target").into_iden(), Alias::new("target_file").into_iden());
    let is =
        |table: &DynIden, column: DeclarationColumn| Expr::col((table.clone(), column.into_iden()));
    let usage = |column: UsageColumn| (UsageColumn::Table, column);
    let by = Expr::col((DeclarationColumn::Table, DeclarationColumn::Id));
    Query::select()
        .columns(Declaration::columns(DeclarationColumn::Table, FileColumn::Table))
        .columns(
            [UsageColumn::Line, UsageColumn::Name, UsageColumn::Package, UsageColumn::Library]
                .map(usage),
        )
        .columns(Declaration::columns(target.clone(), file.clone()))
        .from(UsageColumn::Table)
        .inner_join(DeclarationColumn::Table, by.equals(usage(UsageColumn::By)))
        .inner_join(FileColumn::Table, DeclarationColumn::in_file())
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
    /// Those that `filter` leaves, where the subtree is that of `of`.
    fn find(&self, of: &Declaration, filter: Expr) -> Result<Vec<Usage>> {
        let query = Subtree::from(of.id).with().query(query().and_where(filter).take());
        self.database.read(|on| rows(on, &query, Usage::read))
    }

    /// Where `one`, or something in it, is used from outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_of(&self, one: &Declaration) -> Result<Vec<Usage>> {
        let target = Subtree::has((UsageColumn::Table, UsageColumn::Declaration));
        self.find(one, target.and(Subtree::has((UsageColumn::Table, UsageColumn::By)).not()))
    }

    /// What `one`, or something in it, uses outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_by(&self, one: &Declaration) -> Result<Vec<Usage>> {
        let target = || (UsageColumn::Table, UsageColumn::Declaration);
        let outside = Expr::col(target()).is_null().or(Subtree::has(target()).not());
        self.find(one, Subtree::has((UsageColumn::Table, UsageColumn::By)).and(outside))
    }

    /// Has `references` be all the uses there are.
    pub(crate) fn replace(on: &Connection, references: &[Reference]) -> Result<()> {
        clear(on, UsageColumn::Table)?;
        let row = |one: &Reference| {
            let (file, package, library) = match &one.target {
                graph::Target::Declaration { file, .. } | graph::Target::File { file, .. } => {
                    (Some(*file), None, None)
                }
                graph::Target::External(name) => (None, Some(name.as_str()), None),
                graph::Target::Library(name) => (None, None, Some(name.as_str())),
                graph::Target::Several(_) | graph::Target::Unknown => (None, None, None),
            };
            let name = one.name.text.as_str();
            [
                u32::from(one.from).into(),
                one.line.into(),
                name.into(),
                one.target.declaration().map(u32::from).into(),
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
        fill(on, UsageColumn::Table, columns, references.iter().map(row))
    }
}
