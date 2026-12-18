//! Something declared: a function, a type, a file.

use std::ops::Deref;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// What it is known by until the code is read again.
    pub id: u32,
    /// The path of its file, from the root.
    pub path: String,
    /// What it is: a function, a class.
    pub kind: String,
    /// What it is called.
    pub name: String,
    /// It in one line: what it takes and returns.
    pub says: String,
    /// Its first line, from 1, and its last.
    pub lines: (u32, u32),
    /// The line it starts on with the comments and attributes right above it; its first where
    /// there are none.
    pub lead: u32,
    /// Whether it is test code.
    pub test: bool,
}

impl Symbol {
    /// Where it is: its path, and its first line.
    #[must_use]
    pub fn place(&self) -> String {
        format!("{}:{}", self.path, self.lines.0)
    }

    /// Whether `other` is in it.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        let within = self.lines.0 <= other.lines.0 && other.lines.1 <= self.lines.1;
        // Of two on the same lines, the one that comes later is in the other.
        self.id < other.id && self.path == other.path && within
    }
}

/// Several, in the order they were asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbols(pub Vec<Symbol>);

impl Deref for Symbols {
    type Target = [Symbol];

    fn deref(&self) -> &[Symbol] {
        &self.0
    }
}

/// How they are kept.
pub mod db {
    use std::collections::HashMap;

    use anyhow::{Result, bail};
    use graph::{Graph, Kind, Node};
    use rusqlite::{Connection, Row};
    use sea_query::{
        Alias, DynIden, Expr, ExprTrait as _, Func, IntoIden as _, Order, Query, SelectStatement,
        extension::sqlite::SqliteBinOper,
    };

    use super::{Symbol, Symbols};
    use crate::{
        Store,
        models::file,
        query::{all, fill, run},
        tables::SymbolColumn as Column,
        tables::{FileColumn as File, MentionColumn as Mention, UsedColumn as Used},
    };

    /// How many columns [`parts`] gives.
    pub(crate) const PARTS: usize = 9;

    /// The parts of a symbol, of the tables that are called `symbol` and `file` in a query, as
    /// [`Symbol::read`] takes them.
    pub(crate) fn parts(symbol: &DynIden, file: &DynIden) -> [(DynIden, DynIden); PARTS] {
        let of = |column: Column| (symbol.clone(), column.into_iden());
        [
            of(Column::Id),
            (file.clone(), File::Path.into_iden()),
            of(Column::Kind),
            of(Column::Name),
            of(Column::Says),
            of(Column::First),
            of(Column::Last),
            of(Column::Test),
            of(Column::Lead),
        ]
    }

    impl Symbol {
        /// The one whose [`parts`] start at `at` in `row`.
        pub(crate) fn read(row: &Row, at: usize) -> rusqlite::Result<Self> {
            Ok(Self {
                id: row.get(at)?,
                path: row.get(at + 1)?,
                kind: row.get(at + 2)?,
                name: row.get(at + 3)?,
                says: row.get(at + 4)?,
                lines: (row.get(at + 5)?, row.get(at + 6)?),
                test: row.get(at + 7)?,
                lead: row.get(at + 8)?,
            })
        }
    }

    /// Every one, in the order of the code.
    fn query() -> SelectStatement {
        let of_file = Expr::col((File::Table, File::Id)).equals((Column::Table, Column::File));
        Query::select()
            .columns(parts(&Column::Table.into_iden(), &File::Table.into_iden()))
            .from(Column::Table)
            .inner_join(File::Table, of_file)
            .take()
    }

    fn get(store: &Store, query: &SelectStatement) -> Result<Symbols> {
        store.read(|on| all(on, query, |row| Symbol::read(row, 0))).map(Symbols)
    }

    fn is_one_of(kinds: &[Kind]) -> Expr {
        let kinds = kinds.iter().map(<&str>::from);
        Expr::col((Column::Table, Column::Kind)).is_in(kinds)
    }

    /// What has `name` in what it is called, or is called as that says where it has a `*` for any text: what
    /// is called just so first, and then the most used. Large and small letters are the same.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn named(store: &Store, name: &str, max: u32) -> Result<Symbols> {
        let name = name.to_lowercase();
        let glob = name.replace('[', "[[]").replace('?', "[?]");
        let glob = if glob.contains('*') { glob } else { format!("*{glob}*") };
        let own = || Expr::col((Column::Table, Column::Lower));
        let times = Query::select()
            .expr(Func::count(Expr::col((Used::Table, Used::Symbol))))
            .from(Used::Table)
            .and_where(Expr::col((Used::Table, Used::Symbol)).equals((Column::Table, Column::Id)))
            .take();
        let mut query = query();
        query
            .and_where(own().binary(SqliteBinOper::Glob, glob))
            .and_where(is_one_of(&[Kind::Impl]).not())
            .order_by_expr(own().ne(name), Order::Asc)
            .order_by_expr(Expr::SubQuery(None, Box::new(times.into())), Order::Desc)
            .order_by((Column::Table, Column::Id), Order::Asc)
            .limit(max.into());
        get(store, &query)
    }

    /// The one that `name` is of: a path, a name, also with what it is in, as `Wallet.save`, or, where several are
    /// called so, `path:name` or the line it is on, `path:12`.
    ///
    /// # Errors
    ///
    /// When there is none, or several.
    pub fn one(store: &Store, name: &str) -> Result<Symbol> {
        let at = |path: &str| Expr::col((File::Table, File::Path)).eq(path);
        let mut file = query();
        file.and_where(at(name)).and_where(is_one_of(&[Kind::File]));
        if let Some(file) = get(store, &file)?.0.pop() {
            return Ok(file);
        }
        let (path, own) = name.rsplit_once(':').unwrap_or(("", name));
        let is_called = own.parse::<u32>().map_or_else(
            |_| {
                // A name may have a dot of its own.
                let last = own.rsplit('.').next().unwrap_or(own);
                Expr::col((Column::Table, Column::Name)).is_in([own, last])
            },
            |line| Expr::col((Column::Table, Column::First)).eq(line),
        );
        let mut query = query();
        query
            .and_where(is_called)
            .and_where(is_one_of(&[Kind::Impl, Kind::File]).not())
            .and_where_option((!path.is_empty()).then(|| at(path)))
            .order_by((Column::Table, Column::Id), Order::Asc);
        let mut found = get(store, &query)?.0;
        if own.contains('.') {
            let mut wholes =
                found.iter().map(|one| whole(store, one)).collect::<Result<Vec<_>>>()?.into_iter();
            let is_own = |whole: String| {
                whole.strip_suffix(own).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
            };
            found.retain(|_| wholes.next().is_some_and(is_own));
        }
        match found.len() {
            0 => bail!("`{name}` is nothing that is declared here"),
            1 => Ok(found.remove(0)),
            _ => {
                let places = found.iter().map(|one| format!("{}  {}", one.place(), one.says));
                let places = places.collect::<Vec<_>>().join("\n");
                bail!("`{name}` is several: ask for one by its line\n{places}")
            }
        }
    }

    /// What the file at `path` declares, in its order: what is a part of something is said with that.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn within(store: &Store, path: &str) -> Result<Symbols> {
        let mut query = query();
        query
            .and_where(Expr::col((File::Table, File::Path)).eq(path))
            .and_where(is_one_of(&[Kind::File, Kind::Field, Kind::EnumMember]).not())
            .order_by((Column::Table, Column::Id), Order::Asc);
        get(store, &query)
    }

    /// What is declared in `directory`, or in a file that is that, and neither used anywhere nor written by its name: all
    /// of the project where it is empty. What a type has as it implements something, others ask for.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn unused(store: &Store, directory: &str) -> Result<Symbols> {
        let own = || Expr::col((Column::Table, Column::Id));
        // Of two that are called the same, which is meant may be for a system or a setting to say.
        let (namesake, _) = other();
        let of = |column: Column| Expr::col((namesake.clone(), column.into_iden()));
        let used = Query::select()
            .column((Used::Table, Used::Symbol))
            .from(Used::Table)
            .join_as(
                sea_query::JoinType::InnerJoin,
                Column::Table,
                namesake.clone(),
                of(Column::Id).equals((Used::Table, Used::Symbol)),
            )
            .and_where(of(Column::Name).equals((Column::Table, Column::Name)))
            .and_where(Expr::col((Used::Table, Used::By)).not_equals((Column::Table, Column::Id)))
            .take();
        let name = Expr::col((Mention::Table, Mention::Name));
        let mentioned = Query::select()
            .column((Mention::Table, Mention::By))
            .from(Mention::Table)
            .and_where(name.equals((Column::Table, Column::Name)))
            .and_where(
                Expr::col((Mention::Table, Mention::By)).not_equals((Column::Table, Column::Id)),
            )
            .take();
        let parts = [Kind::File, Kind::Module, Kind::Impl, Kind::Field, Kind::EnumMember];
        let is = |column: Column| Expr::col((Column::Table, column)).eq(true);
        let mut query = query();
        query
            .and_where(file::db::inside(directory))
            .and_where(is_one_of(&parts).not())
            .and_where(is(Column::Test).not())
            .and_where(Expr::col((File::Table, File::Test)).eq(false))
            .and_where(is(Column::Given).not())
            .and_where(Expr::exists(used).not())
            .and_where(Expr::exists(mentioned).not())
            .order_by_expr(own(), Order::Asc);
        get(store, &query)
    }

    /// What `one` is called with all it is in, but for its file: `Wallet.save`.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn whole(store: &Store, one: &Symbol) -> Result<String> {
        let (mut names, mut next) = (Vec::new(), Some(one.id));
        while let Some(id) = next {
            let query = Query::select()
                .columns([Column::Name, Column::Kind, Column::Parent])
                .from(Column::Table)
                .and_where(Expr::col(Column::Id).eq(id))
                .take();
            let read = |row: &Row| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
            let found: Vec<(String, String, Option<u32>)> =
                store.read(|on| all(on, &query, read))?;
            let Some((name, kind, parent)) = found.into_iter().next() else { break };
            if kind != <&str>::from(Kind::File) {
                names.push(name);
            }
            next = parent;
        }
        names.reverse();
        Ok(names.join("."))
    }

    /// How many there are.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn count(store: &Store) -> Result<u32> {
        let query =
            Query::select().expr(Func::count(Expr::col(Column::Id))).from(Column::Table).take();
        let count = store.read(|on| all(on, &query, |row| row.get(0)))?;
        Ok(count.first().copied().unwrap_or_default())
    }

    /// Every one of the file at `path`, that itself first.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn of_file(store: &Store, path: &str) -> Result<Symbols> {
        let mut query = query();
        query
            .and_where(Expr::col((File::Table, File::Path)).eq(path))
            .order_by((Column::Table, Column::Id), Order::Asc);
        get(store, &query)
    }

    /// The one with this `id`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn with(store: &Store, id: u32) -> Result<Symbol> {
        let mut query = query();
        query.and_where(Expr::col((Column::Table, Column::Id)).eq(id));
        match get(store, &query)?.0.pop() {
            Some(one) => Ok(one),
            None => bail!("the code was read again: ask once more"),
        }
    }

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps what `graph` declares; `texts` has what the text of each is known by.
    pub(crate) fn add(on: &Connection, graph: &Graph, texts: &HashMap<u32, Vec<u8>>) -> Result<()> {
        let is_given = |node: &Node| {
            let around = node.declaration.parent.map(|parent| &graph.nodes[parent.index()]);
            around.is_some_and(|around| !around.declaration.signature.implements.is_empty())
        };
        let row = |node: &Node| {
            [
                u32::from(node.id).into(),
                node.file.into(),
                node.declaration.parent.map(u32::from).into(),
                <&str>::from(node.declaration.kind).into(),
                node.declaration.name.as_str().into(),
                node.declaration.name.to_lowercase().into(),
                graph.line(node).into(),
                node.declaration.lines.first.into(),
                node.declaration.lines.last.into(),
                node.declaration.lead.into(),
                node.declaration.public.into(),
                node.test.into(),
                is_given(node).into(),
                texts.get(&node.id.into()).cloned().into(),
            ]
        };
        let columns = [
            Column::Id,
            Column::File,
            Column::Parent,
            Column::Kind,
            Column::Name,
            Column::Lower,
            Column::Says,
            Column::First,
            Column::Last,
            Column::Lead,
            Column::Public,
            Column::Test,
            Column::Given,
            Column::Text,
        ];
        fill(on, Column::Table, columns, graph.nodes.iter().map(row))
    }

    /// What another symbol is called in a query that has one already, and its file.
    pub(crate) fn other() -> (DynIden, DynIden) {
        (Alias::new("other").into_iden(), Alias::new("place").into_iden())
    }
}
