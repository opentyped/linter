use anyhow::Result;
use rusqlite::Connection;
use sea_query::{
    Alias, DynIden, Expr, ExprTrait as _, IntoIden as _, JoinType, Order, Query, SelectStatement,
};

use super::{Declaration, DeclarationColumn, FileColumn, Reference, ReferenceColumn, declaration};
use crate::database::{Database, clear, fill, rows};

/// What uses what in the code, as last read.
pub struct References<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for References<'a> {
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
    let reference = |column: ReferenceColumn| (ReferenceColumn::Table, column);
    let by = Expr::col((DeclarationColumn::Table, DeclarationColumn::Id));
    Query::select()
        .columns(Declaration::columns(DeclarationColumn::Table, FileColumn::Table))
        .columns(
            [
                ReferenceColumn::Line,
                ReferenceColumn::Name,
                ReferenceColumn::External,
                ReferenceColumn::Library,
            ]
            .map(reference),
        )
        .columns(Declaration::columns(target.clone(), file.clone()))
        .from(ReferenceColumn::Table)
        .inner_join(DeclarationColumn::Table, by.equals(reference(ReferenceColumn::By)))
        .inner_join(FileColumn::Table, DeclarationColumn::in_file())
        .join_as(
            JoinType::LeftJoin,
            DeclarationColumn::Table,
            target.clone(),
            is(&target, DeclarationColumn::Id).equals(reference(ReferenceColumn::Declaration)),
        )
        .join_as(
            JoinType::LeftJoin,
            FileColumn::Table,
            file.clone(),
            is(&target, DeclarationColumn::File).equals((file, FileColumn::Id.into_iden())),
        )
        .group_by_columns(
            [ReferenceColumn::By, ReferenceColumn::Name, ReferenceColumn::Line].map(reference),
        )
        .order_by(reference(ReferenceColumn::By), Order::Asc)
        .order_by(reference(ReferenceColumn::Line), Order::Asc)
        .take()
}

impl References<'_> {
    /// Those that `filter` leaves, where the subtree is that of `of`.
    fn find(&self, of: &Declaration, filter: Expr) -> Result<Vec<Reference>> {
        let query =
            declaration::Subtree::from(of.id).with().query(query().and_where(filter).take());
        self.database.read(|on| rows(on, &query, Reference::read))
    }

    /// Where `one`, or something in it, is used from outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_of(&self, one: &Declaration) -> Result<Vec<Reference>> {
        let is_in = |column| declaration::Subtree::has((ReferenceColumn::Table, column));
        self.find(one, is_in(ReferenceColumn::Declaration).and(is_in(ReferenceColumn::By).not()))
    }

    /// What `one`, or something in it, uses outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_by(&self, one: &Declaration) -> Result<Vec<Reference>> {
        let is_in = |column| declaration::Subtree::has((ReferenceColumn::Table, column));
        let target = Expr::col((ReferenceColumn::Table, ReferenceColumn::Declaration));
        let outside = target.is_null().or(is_in(ReferenceColumn::Declaration).not());
        self.find(one, is_in(ReferenceColumn::By).and(outside))
    }

    /// Has `references` be all the uses there are.
    pub(crate) fn replace(on: &Connection, references: &[graph::Reference]) -> Result<()> {
        clear(on, ReferenceColumn::Table)?;
        let row = |one: &graph::Reference| {
            let (file, external, library) = match &one.target {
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
                external.into(),
                library.into(),
            ]
        };
        let columns = [
            ReferenceColumn::By,
            ReferenceColumn::Line,
            ReferenceColumn::Name,
            ReferenceColumn::Declaration,
            ReferenceColumn::File,
            ReferenceColumn::External,
            ReferenceColumn::Library,
        ];
        fill(on, ReferenceColumn::Table, columns, references.iter().map(row))
    }
}
