//! One thing using another.

use std::ops::Deref;

use crate::Symbol;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usage {
    /// What uses it.
    pub by: Symbol,
    /// On which line.
    pub line: u32,
    /// What is named, in full.
    pub name: String,
    /// What that is, when that is certain.
    pub of: Option<Symbol>,
    /// The package from outside it is of, when it is of one.
    pub package: Option<String>,
    /// What of the language itself it is of, when it is: `std`.
    pub library: Option<String>,
}

/// Several, as they are written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Usages(pub Vec<Usage>);

impl Deref for Usages {
    type Target = [Usage];

    fn deref(&self) -> &[Usage] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use anyhow::Result;
    use graph::{Graph, Reference, Target};
    use rusqlite::{Connection, Row};
    use sea_query::{
        CommonTableExpression, Expr, ExprTrait as _, IntoIden as _, Order, Query, SelectStatement,
        UnionType, WithClause,
    };

    use super::{Usage, Usages};
    use crate::{
        Store, Symbol,
        models::symbol::db::{PARTS, other, parts},
        query::{all, fill, run},
        tables::UsedColumn as Column,
        tables::{FileColumn as File, SymbolColumn as Symbols},
    };

    /// What a symbol is, and all that is in it, in a query.
    const INSIDE: &str = "inside";

    impl Usage {
        fn read(row: &Row) -> rusqlite::Result<Self> {
            let is_known = row.get::<_, Option<u32>>(PARTS + 4)?.is_some();
            Ok(Self {
                by: Symbol::read(row, 0)?,
                line: row.get(PARTS)?,
                name: row.get(PARTS + 1)?,
                package: row.get(PARTS + 2)?,
                library: row.get(PARTS + 3)?,
                of: is_known.then(|| Symbol::read(row, PARTS + 4)).transpose()?,
            })
        }
    }

    /// Every one, with both of its sides.
    fn query() -> SelectStatement {
        let (symbol, file) = other();
        let is = |table: &sea_query::DynIden, column: Symbols| {
            Expr::col((table.clone(), column.into_iden()))
        };
        let own = Symbols::Table.into_iden();
        Query::select()
            .columns(parts(&own, &File::Table.into_iden()))
            .columns(
                [Column::Line, Column::Name, Column::Package, Column::Library]
                    .map(|it| (Column::Table, it)),
            )
            .columns(parts(&symbol, &file))
            .from(Column::Table)
            .inner_join(Symbols::Table, is(&own, Symbols::Id).equals((Column::Table, Column::By)))
            .inner_join(File::Table, is(&own, Symbols::File).equals((File::Table, File::Id)))
            .join_as(
                sea_query::JoinType::LeftJoin,
                Symbols::Table,
                symbol.clone(),
                is(&symbol, Symbols::Id).equals((Column::Table, Column::Symbol)),
            )
            .join_as(
                sea_query::JoinType::LeftJoin,
                File::Table,
                file.clone(),
                is(&symbol, Symbols::File).equals((file, File::Id.into_iden())),
            )
            // What says the same twice on one line says it once.
            .group_by_columns(
                [Column::By, Column::Name, Column::Line].map(|column| (Column::Table, column)),
            )
            .order_by((Column::Table, Column::By), Order::Asc)
            .order_by((Column::Table, Column::Line), Order::Asc)
            .take()
    }

    /// Whether what is in `column` is in the symbol that is asked for.
    fn is_inside(column: Column) -> Expr {
        let inside = Query::select().column(Symbols::Id).from(INSIDE).take();
        Expr::col((Column::Table, column)).in_subquery(inside)
    }

    /// Those that `filter` leaves, where `inside` is `of` and all that is in it.
    fn get(store: &Store, of: &Symbol, filter: Expr) -> Result<Usages> {
        let below = Query::select()
            .column((Symbols::Table, Symbols::Id))
            .from(Symbols::Table)
            .inner_join(
                INSIDE,
                Expr::col((Symbols::Table, Symbols::Parent)).equals((INSIDE, Symbols::Id)),
            )
            .take();
        let inside =
            Query::select().expr(Expr::val(of.id)).union(UnionType::Distinct, below).take();
        let inside = CommonTableExpression::new()
            .query(inside)
            .column(Symbols::Id)
            .table_name(INSIDE)
            .to_owned();
        let used = query().and_where(filter).take();
        let query = WithClause::new().recursive(true).cte(inside).to_owned().query(used);
        store.read(|on| all(on, &query, Usage::read)).map(Usages)
    }

    /// Where `one`, or something in it, is used from outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn of(store: &Store, one: &Symbol) -> Result<Usages> {
        get(store, one, is_inside(Column::Symbol).and(is_inside(Column::By).not()))
    }

    /// What `one`, or something in it, uses outside it.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn by(store: &Store, one: &Symbol) -> Result<Usages> {
        let unknown = Expr::col((Column::Table, Column::Symbol)).is_null();
        let outside = unknown.or(is_inside(Column::Symbol).not());
        get(store, one, is_inside(Column::By).and(outside))
    }

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps what uses what in `graph`.
    pub(crate) fn add(on: &Connection, graph: &Graph) -> Result<()> {
        let row = |one: &Reference| {
            let (file, package, library) = match &one.target {
                Target::File(file) => (Some(*file), None, None),
                Target::External(name) => (None, Some(name.as_str()), None),
                Target::Library(name) => (None, None, Some(name.as_str())),
                Target::Several(_) | Target::Unknown => (None, None, None),
            };
            let name = one.name.text.as_str();
            [
                u32::from(one.from).into(),
                one.line.into(),
                name.into(),
                one.to.map(u32::from).into(),
                file.into(),
                package.into(),
                library.into(),
            ]
        };
        let columns = [
            Column::By,
            Column::Line,
            Column::Name,
            Column::Symbol,
            Column::File,
            Column::Package,
            Column::Library,
        ];
        fill(on, Column::Table, columns, graph.references.iter().map(row))
    }
}
