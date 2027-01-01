//! Something declared, what it is known by, and it with all it holds.

use std::{borrow::Cow, collections::HashMap};

use graph::{Graph, Kind};
use position::Lines;
use rusqlite::{
    Row,
    types::{FromSql, FromSqlResult, Type, ValueRef},
};
use sea_query::{
    CommonTableExpression, DynIden, Expr, ExprTrait as _, Iden, IntoColumnRef, IntoIden, Query,
    SelectStatement, UnionType, Value, WithClause,
};
use strum::VariantArray as _;

use super::FileColumn;
use crate::database::line;

/// Something declared: a file, a type, a function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// What it is known by until the code is read again.
    pub id: Id,
    /// The path of its file, from the root.
    pub path: String,
    /// What it is: a function, a class.
    pub kind: Kind,
    /// What it is called.
    pub name: String,
    selector: Selector,
    /// It in one line: what it takes and returns.
    pub signature: String,
    /// Its own lines, from where it starts to where it ends.
    pub body: Lines,
    /// Its lines with what leads it: from its comments and attributes right above it to its end.
    pub lines: Lines,
    /// Whether it is test code.
    pub test: bool,
}

/// How a selection is addressed and which declarations it covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Selector {
    qualified: String,
    named: Option<String>,
    subtree_end: Id,
    owner: Option<Id>,
}

impl Selector {
    /// Compute each file's selectors in source order. The last descendant and owner
    /// are part of the same address persisted for later subtree lookups.
    fn all(graph: &Graph) -> impl Iterator<Item = (&graph::Declaration, Self)> {
        let ends = Self::subtree_ends(graph);
        let addresses = graph.files.iter().flat_map(|file| {
            let nodes = graph.declarations_of(file);
            let names: Vec<_> = nodes.iter().map(|node| Self::qualified(graph, node)).collect();
            let labels = Self::labels(nodes, &names);
            nodes.iter().zip(names).zip(labels)
        });
        addresses.map(move |((node, qualified), named)| {
            let subtree_end = Id(ends[node.id.index()]);
            let owner = node.types.owner.map(|id| Id(id.into()));
            (node, Self { qualified, named, subtree_end, owner })
        })
    }

    /// Its name after those of all that hold `node` in `graph`, the file left out.
    fn qualified(graph: &Graph, node: &graph::Declaration) -> String {
        let chain = std::iter::once(node).chain(graph.around(node));
        let mut chain = chain.take_while(|one| one.syntax.kind != Kind::File).peekable();
        let mut names = Vec::new();
        while let Some(one) = chain.next() {
            names.push(one.syntax.name.as_str());
            // A receiver declared outside its type has no enclosing type in the syntax tree.
            if chain.peek().is_none() {
                names.extend(one.syntax.signature.owner.as_deref());
            }
        }
        names.reverse();
        names.join(".")
    }

    /// Count repeated names and impl blocks in source order within the file.
    fn labels(nodes: &[graph::Declaration], names: &[String]) -> Vec<Option<String>> {
        let mut lines = HashMap::new();
        let mut labels = HashMap::new();
        let visible =
            |node: &graph::Declaration| !Declaration::CONTAINERS.contains(&node.syntax.kind);
        for (node, name) in nodes.iter().zip(names).filter(|(node, _)| visible(node)) {
            *lines.entry(node.syntax.lines.first).or_insert(0_u32) += 1;
            labels.entry(name).or_insert((0_u32, 0_u32)).0 += 1;
        }
        let mut implementations = 0;
        let select = |(node, name): (&graph::Declaration, &String)| {
            if node.syntax.kind == Kind::Impl {
                implementations += 1;
                return Some(format!("impl#{implementations}"));
            }
            if node.syntax.kind == Kind::File {
                return None;
            }
            let (count, ordinal) = labels.get_mut(name)?;
            *ordinal += 1;
            (lines[&node.syntax.lines.first] > 1)
                .then(|| if *count == 1 { name.clone() } else { format!("{name}#{ordinal}") })
        };
        nodes.iter().zip(names).map(select).collect()
    }

    /// Declarations are in syntax order. Propagate each subtree's last id to its parent.
    fn subtree_ends(graph: &Graph) -> Vec<u32> {
        let mut ends: Vec<_> = graph.declarations.iter().map(|node| u32::from(node.id)).collect();
        for node in graph.declarations.iter().rev() {
            if let Some(parent) = node.syntax.parent {
                ends[parent.index()] = std::cmp::max(ends[parent.index()], ends[node.id.index()]);
            }
        }
        ends
    }

    /// A colon separates the path from its selector, and a double colon can name
    /// a scope. Keep both literal in quoted names without changing the label.
    fn escape(name: &str) -> Cow<'_, str> {
        if name.contains(['%', ':']) {
            Cow::Owned(name.replace('%', "%25").replace(':', "%3A"))
        } else {
            Cow::Borrowed(name)
        }
    }

    pub(super) fn unescape(name: &str) -> Cow<'_, str> {
        if name.contains('%') {
            Cow::Owned(name.replace("%3A", ":").replace("%25", "%"))
        } else {
            Cow::Borrowed(name)
        }
    }
}

impl Declaration {
    /// Files and impls do not compete with declarations by ordinary name or line.
    pub(crate) const CONTAINERS: [Kind; 2] = [Kind::File, Kind::Impl];

    /// One row per declaration in source order. The order of values matches `COLUMNS`.
    pub(super) fn rows(graph: &Graph) -> impl Iterator<Item = [Value; 17]> {
        Selector::all(graph).map(|(node, selector)| {
            let parent = node.syntax.parent.map(|id| &graph.declarations[id.index()]);
            let implementing =
                parent.is_some_and(|one| !one.syntax.signature.implements.is_empty());
            [
                u32::from(node.id).into(),
                u32::from(node.file).into(),
                node.syntax.parent.map(u32::from).into(),
                <&str>::from(node.syntax.kind).into(),
                node.syntax.name.as_str().into(),
                node.syntax.name.to_lowercase().into(),
                selector.qualified.into(),
                graph.signature(node).into(),
                u32::from(node.syntax.lines.first).into(),
                u32::from(node.syntax.lines.last).into(),
                u32::from(node.syntax.source.lead).into(),
                node.test.into(),
                implementing.into(),
                crate::document::is_entrypoint(graph, node).into(),
                selector.named.into(),
                selector.subtree_end.into(),
                selector.owner.map(|id| id.0).into(),
            ]
        })
    }

    pub(super) const COLUMNS: [DeclarationColumn; 17] = [
        DeclarationColumn::Id,
        DeclarationColumn::File,
        DeclarationColumn::Parent,
        DeclarationColumn::Kind,
        DeclarationColumn::Name,
        DeclarationColumn::Lowercase,
        DeclarationColumn::Qualified,
        DeclarationColumn::Signature,
        DeclarationColumn::First,
        DeclarationColumn::Last,
        DeclarationColumn::Lead,
        DeclarationColumn::Test,
        DeclarationColumn::Implementing,
        DeclarationColumn::Entrypoint,
        DeclarationColumn::Selector,
        DeclarationColumn::SubtreeEnd,
        DeclarationColumn::Owner,
    ];

    /// How many columns of a row it is read from.
    pub(crate) const WIDTH: usize = 13;

    /// Its name with its enclosing types, excluding the file.
    #[must_use]
    pub fn qualified(&self) -> &str {
        &self.selector.qualified
    }

    /// Use the first line unless multiple declarations start there.
    #[must_use]
    pub fn place(&self) -> String {
        match &self.selector.named {
            Some(name) => format!("{}:{}", self.path, Selector::escape(name)),
            None => format!("{}:{}", self.path, self.body.first),
        }
    }

    /// Whether `other` descends from it in the syntax tree.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        self.id < other.id && other.id <= self.selector.subtree_end
    }

    /// A method can belong to a type even when written outside its body.
    #[must_use]
    pub fn owns(&self, other: &Self) -> bool {
        other.selector.owner == Some(self.id)
    }

    pub(super) fn selected_by(&self, name: &str) -> bool {
        self.selector.named.as_deref() == Some(name)
    }

    /// The columns it is read from, of the tables that are called `declaration` and `file` in a query, as
    /// [`Declaration::read`] takes them.
    pub(crate) fn columns(
        declaration: impl IntoIden,
        file: impl IntoIden,
    ) -> [(DynIden, DynIden); Self::WIDTH] {
        let declaration = declaration.into_iden();
        let of = |column: DeclarationColumn| (declaration.clone(), column.into_iden());
        [
            of(DeclarationColumn::Id),
            (file.into_iden(), FileColumn::Path.into_iden()),
            of(DeclarationColumn::Kind),
            of(DeclarationColumn::Name),
            of(DeclarationColumn::Qualified),
            of(DeclarationColumn::Signature),
            of(DeclarationColumn::First),
            of(DeclarationColumn::Last),
            of(DeclarationColumn::Test),
            of(DeclarationColumn::Lead),
            of(DeclarationColumn::Selector),
            of(DeclarationColumn::SubtreeEnd),
            of(DeclarationColumn::Owner),
        ]
    }

    /// The one whose [`Declaration::columns`] start at `at` in `row`.
    pub(crate) fn read(row: &Row, at: usize) -> rusqlite::Result<Self> {
        let kind: String = row.get(at + 2)?;
        let wrong =
            |error| rusqlite::Error::FromSqlConversionFailure(at + 2, Type::Text, Box::new(error));
        let body = Lines { first: line(row, at + 6)?, last: line(row, at + 7)? };
        Ok(Self {
            id: row.get(at)?,
            path: row.get(at + 1)?,
            kind: kind.parse().map_err(wrong)?,
            name: row.get(at + 3)?,
            selector: Selector {
                qualified: row.get(at + 4)?,
                named: row.get(at + 10)?,
                subtree_end: row.get(at + 11)?,
                owner: row.get(at + 12)?,
            },
            signature: row.get(at + 5)?,
            body,
            test: row.get(at + 8)?,
            lines: Lines { first: line(row, at + 9)?, last: body.last },
        })
    }
}

/// What a declaration is known by until the code is read again: of two in a file, the one declared first is
/// the less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

impl FromSql for Id {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        u32::column_result(value).map(Self)
    }
}

impl From<Id> for Value {
    fn from(id: Id) -> Self {
        id.0.into()
    }
}

/// Whether the declaration that `table` stands for in a query is of a kind that `is` says.
pub(crate) fn is_kind(table: impl IntoIden, is: impl Fn(Kind) -> bool) -> Expr {
    let kinds = Kind::VARIANTS.iter().copied().filter(|kind| is(*kind)).map(<&str>::from);
    Expr::col((table.into_iden(), DeclarationColumn::Kind.into_iden())).is_in(kinds)
}

/// The table declarations are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "code_declaration"]
pub(crate) enum DeclarationColumn {
    Table,
    Id,
    File,
    /// What holds it: none for a file.
    Parent,
    Kind,
    Name,
    /// The name in small letters: `SQLite` knows those of English alone.
    Lowercase,
    Qualified,
    Signature,
    First,
    Last,
    /// Where it starts with the comments and attributes right above it.
    Lead,
    Test,
    /// Whether it is there as what holds it implements something, and is asked for by that.
    Implementing,
    Entrypoint,
    Selector,
    SubtreeEnd,
    Owner,
    /// What its text is known by.
    Digest,
}

impl DeclarationColumn {
    /// Whether a declaration is in the file it is joined with.
    pub(crate) fn in_file() -> Expr {
        Expr::col((FileColumn::Table, FileColumn::Id)).equals((Self::Table, Self::File))
    }
}

/// A declaration and all it holds, at any depth, as a query has them.
pub(crate) struct Subtree(Id);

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

impl From<Id> for Subtree {
    fn from(id: Id) -> Self {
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
