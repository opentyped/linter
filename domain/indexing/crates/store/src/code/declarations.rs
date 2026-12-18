//! What is declared in the code, as last read.

use std::collections::HashMap;

use anyhow::{Result, bail};
use graph::{Graph, Kind, Node};
use rusqlite::Connection;
use sea_query::{
    Expr, ExprTrait as _, Func, IntoIden as _, JoinType, Order, Query, SelectStatement,
    extension::sqlite::SqliteBinOper,
};

use super::{
    CONTAINERS, Declaration, DeclarationColumn, FileColumn, Files, MEMBERS, MentionColumn,
    UsageColumn,
};
use crate::db::{Database, clear, fill, rows};

/// All of it.
pub struct Declarations<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Declarations<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

/// Every one, with the path of its file.
fn query() -> SelectStatement {
    let (declaration, file) = (DeclarationColumn::Table, FileColumn::Table);
    let of_file = Expr::col((file, FileColumn::Id)).equals((declaration, DeclarationColumn::File));
    Query::select()
        .columns(Declaration::columns(&declaration.into_iden(), &file.into_iden()))
        .from(declaration)
        .inner_join(file, of_file)
        .take()
}

/// Whether a declaration is of one of `kinds`.
fn is_one_of(kinds: &[Kind]) -> Expr {
    let kinds = kinds.iter().map(|kind| kind.as_str());
    Expr::col((DeclarationColumn::Table, DeclarationColumn::Kind)).is_in(kinds)
}

/// Whether a declaration is in the file at `path`.
fn is_in(path: &str) -> Expr {
    Expr::col((FileColumn::Table, FileColumn::Path)).eq(path)
}

/// Its name after those of all that hold `node` in `graph`, the file left out.
fn qualified(graph: &Graph, node: &Node) -> String {
    let mut names = Vec::new();
    let mut next = Some(node);
    while let Some(one) = next {
        if one.kind != Kind::File {
            names.push(one.name.as_str());
        }
        next = one.parent.map(|parent| &graph.nodes[parent as usize]);
    }
    names.reverse();
    names.join(".")
}

impl Declarations<'_> {
    fn find(&self, query: &SelectStatement) -> Result<Vec<Declaration>> {
        self.database.read(|on| rows(on, query, |row| Declaration::read(row, 0)))
    }

    /// What has `name` in what it is called, or is called as that says where it has a `*` for any text: what
    /// is called just so first, then the most used, then as declared. Large and small letters are the same.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_called(&self, name: &str, max: u32) -> Result<Vec<Declaration>> {
        let name = name.to_lowercase();
        let glob = name.replace('[', "[[]").replace('?', "[?]");
        let glob = if glob.contains('*') { glob } else { format!("*{glob}*") };
        let own = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Lowercase));
        let target = || Expr::col((UsageColumn::Table, UsageColumn::Declaration));
        let times = Query::select()
            .expr(Func::count(target()))
            .from(UsageColumn::Table)
            .and_where(target().equals((DeclarationColumn::Table, DeclarationColumn::Id)))
            .take();
        let mut query = query();
        query
            .and_where(own().binary(SqliteBinOper::Glob, glob))
            .and_where(is_one_of(&[Kind::Impl]).not())
            .order_by_expr(own().ne(name), Order::Asc)
            .order_by_expr(Expr::SubQuery(None, Box::new(times.into())), Order::Desc)
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc)
            .limit(max.into());
        self.find(&query)
    }

    /// The one that `name` is of: a path, a name, also after those of what holds it, as `Wallet.save`, or,
    /// where several are called so, `path:name` or the line it begins on, `path:12`.
    ///
    /// # Errors
    ///
    /// When there is none, or several.
    pub fn get_named(&self, name: &str) -> Result<Declaration> {
        let mut file = query();
        file.and_where(is_in(name)).and_where(is_one_of(&[Kind::File]));
        if let Some(file) = self.find(&file)?.pop() {
            return Ok(file);
        }
        let (path, own) = name.rsplit_once(':').unwrap_or(("", name));
        let is_called = own.parse::<u32>().map_or_else(
            |_| {
                // A name may have a dot of its own.
                let last = own.rsplit('.').next().unwrap_or(own);
                Expr::col((DeclarationColumn::Table, DeclarationColumn::Name)).is_in([own, last])
            },
            |line| Expr::col((DeclarationColumn::Table, DeclarationColumn::First)).eq(line),
        );
        let mut query = query();
        query
            .and_where(is_called)
            .and_where(is_one_of(&CONTAINERS).not())
            .and_where_option((!path.is_empty()).then(|| is_in(path)))
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc);
        let mut found = self.find(&query)?;
        if own.contains('.') {
            let is_own = |qualified: &str| {
                let rest = qualified.strip_suffix(own);
                rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
            };
            found.retain(|one| is_own(&one.qualified));
        }
        match found.len() {
            0 => bail!("`{name}` is nothing that is declared here"),
            1 => Ok(found.remove(0)),
            _ => {
                let places = found.iter().map(|one| format!("{}  {}", one.place(), one.signature));
                let places = places.collect::<Vec<_>>().join("\n");
                bail!("`{name}` is several: ask for one by its line\n{places}")
            }
        }
    }

    /// The one known by `id`.
    pub(crate) fn get_by_id(&self, id: super::Id) -> Result<Declaration> {
        let mut query = query();
        query.and_where(Expr::col((DeclarationColumn::Table, DeclarationColumn::Id)).eq(id));
        match self.find(&query)?.pop() {
            Some(one) => Ok(one),
            None => bail!("the code was read again: ask once more"),
        }
    }

    /// What the file at `path` declares, as declared, to be shown of it: what is a part of something is
    /// shown with that.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_outline(&self, path: &str) -> Result<Vec<Declaration>> {
        let mut query = query();
        query
            .and_where(is_in(path))
            .and_where(is_one_of(&[Kind::File]).not())
            .and_where(is_one_of(&MEMBERS).not())
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc);
        self.find(&query)
    }

    /// Every one of the file at `path`, as declared: that itself first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_in_file(&self, path: &str) -> Result<Vec<Declaration>> {
        let mut query = query();
        query
            .and_where(is_in(path))
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc);
        self.find(&query)
    }

    /// What is declared in `directory`, or in a file that is that, and neither used anywhere nor written by its
    /// name, as declared: all of the code where it is empty. What a type has as it implements something,
    /// others ask for.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_unused(&self, directory: &str) -> Result<Vec<Declaration>> {
        let own = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Id));
        // Of two that are called the same, which is meant may be for a system or a setting to say.
        let (namesake, _) = DeclarationColumn::second();
        let of = |column: DeclarationColumn| Expr::col((namesake.clone(), column.into_iden()));
        let by = || Expr::col((UsageColumn::Table, UsageColumn::By));
        let used = Query::select()
            .column((UsageColumn::Table, UsageColumn::Declaration))
            .from(UsageColumn::Table)
            .join_as(
                JoinType::InnerJoin,
                DeclarationColumn::Table,
                namesake.clone(),
                of(DeclarationColumn::Id).equals((UsageColumn::Table, UsageColumn::Declaration)),
            )
            .and_where(
                of(DeclarationColumn::Name)
                    .equals((DeclarationColumn::Table, DeclarationColumn::Name)),
            )
            .and_where(by().not_equals((DeclarationColumn::Table, DeclarationColumn::Id)))
            .take();
        let named = Expr::col((MentionColumn::Table, MentionColumn::Name));
        let mentioned = Query::select()
            .column((MentionColumn::Table, MentionColumn::By))
            .from(MentionColumn::Table)
            .and_where(named.equals((DeclarationColumn::Table, DeclarationColumn::Name)))
            .and_where(
                Expr::col((MentionColumn::Table, MentionColumn::By))
                    .not_equals((DeclarationColumn::Table, DeclarationColumn::Id)),
            )
            .take();
        // Only what a reader may take away: not a part of something else, nor what holds others.
        let parts = [Kind::File, Kind::Module, Kind::Impl, Kind::Field, Kind::EnumMember];
        let is = |column: DeclarationColumn| Expr::col((DeclarationColumn::Table, column)).eq(true);
        let mut query = query();
        query
            .and_where(Files::inside(directory))
            .and_where(is_one_of(&parts).not())
            .and_where(is(DeclarationColumn::Test).not())
            .and_where(Expr::col((FileColumn::Table, FileColumn::Test)).eq(false))
            .and_where(is(DeclarationColumn::Implementing).not())
            .and_where(Expr::exists(used).not())
            .and_where(Expr::exists(mentioned).not())
            .order_by_expr(own(), Order::Asc);
        self.find(&query)
    }

    /// How many there are, files counted.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn count(&self) -> Result<u32> {
        let query = Query::select()
            .expr(Func::count(Expr::col(DeclarationColumn::Id)))
            .from(DeclarationColumn::Table)
            .take();
        let count = self.database.read(|on| rows(on, &query, |row| row.get(0)))?;
        Ok(count.first().copied().unwrap_or_default())
    }

    /// Has what `graph` declares be all there is; `digests` has what the text of each is known by.
    pub(crate) fn replace(
        on: &Connection,
        graph: &Graph,
        digests: &HashMap<u32, Vec<u8>>,
    ) -> Result<()> {
        clear(on, DeclarationColumn::Table)?;
        let is_implementing = |node: &Node| {
            let around = node.parent.map(|parent| &graph.nodes[parent as usize]);
            around.is_some_and(|around| !around.signature.implements.is_empty())
        };
        let row = |node: &Node| {
            [
                node.id.into(),
                node.file.into(),
                node.parent.into(),
                node.kind.as_str().into(),
                node.name.as_str().into(),
                node.name.to_lowercase().into(),
                qualified(graph, node).into(),
                graph.line(node).into(),
                node.span.first.into(),
                node.span.last.into(),
                node.test.into(),
                is_implementing(node).into(),
                digests.get(&node.id).cloned().into(),
            ]
        };
        let columns = [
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
            DeclarationColumn::Test,
            DeclarationColumn::Implementing,
            DeclarationColumn::Digest,
        ];
        fill(on, DeclarationColumn::Table, columns, graph.nodes.iter().map(row))
    }
}
