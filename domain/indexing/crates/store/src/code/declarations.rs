use anyhow::{Result, bail};
use error::Kind as FailureKind;
use graph::{Graph, Kind};
use rusqlite::{Connection, Row};
use sea_query::{
    Alias, Expr, ExprTrait as _, Func, IntoIden as _, JoinType, Order, Query, SelectStatement,
    extension::sqlite::SqliteBinOper,
};

use super::{
    Declaration, DeclarationColumn, Directory, FileColumn, MentionColumn, ReferenceColumn,
    declaration::{self, Selector},
};
use crate::database::{Database, clear, fill, row, rows};

/// What is declared in the code, as last read.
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
    Query::select()
        .columns(Declaration::columns(DeclarationColumn::Table, FileColumn::Table))
        .from(DeclarationColumn::Table)
        .inner_join(FileColumn::Table, DeclarationColumn::in_file())
        .take()
}

/// Whether a declaration is in the file at `path`.
fn is_in(path: &str) -> Expr {
    Expr::col((FileColumn::Table, FileColumn::Path)).eq(path)
}

/// What `own` may name, as declared, in the file at `path` where that is not empty: what begins on that line,
/// where it is a number, and else what is called so, or by its last part after a `.`; then its qualified name is
/// `own`, or ends in it after a `.`. Impl blocks require their explicit selector.
fn named(path: &str, own: &str, selector: &str) -> SelectStatement {
    let column = |column: DeclarationColumn| Expr::col((DeclarationColumn::Table, column));
    let is_called = own.parse::<u32>().map_or_else(
        |_| {
            // A name may have a dot of its own.
            let last = own.rsplit_once('.').map_or(own, |(_, last)| last);
            column(DeclarationColumn::Name).is_in([own, last])
        },
        |line| column(DeclarationColumn::First).eq(line),
    );
    // `let.save` is not `Wallet.save`: a qualified name ends in a name after a dot.
    let tail = format!(".{own}");
    let from_end = Expr::val(0).sub(Func::char_length(tail.as_str()));
    let end = Func::cust("substr").arg(column(DeclarationColumn::Qualified)).arg(from_end);
    let is_own = column(DeclarationColumn::Qualified).eq(own).or(Expr::expr(end).eq(tail));
    let by_name = if own.contains('.') { is_called.and(is_own) } else { is_called };
    let is_container = |kind| Declaration::CONTAINERS.contains(&kind);
    let mut matches =
        by_name.and(declaration::is_kind(DeclarationColumn::Table, is_container).not());
    // Exact selectors also cover quoted names and otherwise anonymous impl blocks.
    if !path.is_empty() {
        matches = matches.or(column(DeclarationColumn::Selector).eq(selector));
    }
    let mut query = query();
    query
        .and_where(matches)
        .and_where_option((!path.is_empty()).then(|| is_in(path)))
        .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc);
    query
}

impl Declarations<'_> {
    fn find(&self, query: &SelectStatement) -> Result<Vec<Declaration>> {
        self.database.read(|on| rows(on, query, |row| Declaration::read(row, 0)))
    }

    /// Conventional program startup functions, excluding tests and ordinary build scripts.
    ///
    /// # Errors
    /// When the store cannot be read.
    pub fn entrypoints(&self) -> Result<Vec<Declaration>> {
        let mut query = query();
        query
            .and_where(
                Expr::col((DeclarationColumn::Table, DeclarationColumn::Entrypoint)).eq(true),
            )
            .order_by((DeclarationColumn::Table, DeclarationColumn::Id), Order::Asc);
        self.find(&query)
    }

    /// What has `name` in what it is called, or is called as that says where it has a `*` for any text: what
    /// is called just so first, then the most used, then as declared. Large and small letters are the same.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_by_name(&self, name: &str, max: u32) -> Result<Vec<Declaration>> {
        let name = name.to_lowercase();
        let glob = name.replace('[', "[[]").replace('?', "[?]");
        let glob = if glob.contains('*') { glob } else { format!("*{glob}*") };
        let own = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Lowercase));
        let target = || Expr::col((ReferenceColumn::Table, ReferenceColumn::Declaration));
        let times = Query::select()
            .expr(Func::count(target()))
            .from(ReferenceColumn::Table)
            .and_where(target().equals((DeclarationColumn::Table, DeclarationColumn::Id)))
            .take();
        let mut query = query();
        query
            .and_where(own().binary(SqliteBinOper::Glob, glob))
            .and_where(
                declaration::is_kind(DeclarationColumn::Table, |kind| kind == Kind::Impl).not(),
            )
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
        let mut found = self.find_named(name, &Directory::default())?;
        match found.len() {
            0 => bail!(FailureKind::NotFound.message(format!(
                "No declaration named `{name}`. Search by name or supply a file and line."
            ))),
            1 => Ok(found.remove(0)),
            _ => {
                let places = found.iter().map(|one| format!("{}  {}", one.place(), one.signature));
                let places = places.collect::<Vec<_>>().join("\n");
                bail!(
                    FailureKind::InvalidArgument.message(format!(
                        "`{name}` is several: select one of these targets\n{places}"
                    ))
                )
            }
        }
    }

    /// All declarations matching a selector inside one file or directory.
    ///
    /// # Errors
    /// When the index cannot be read.
    pub fn find_named(&self, name: &str, within: &Directory) -> Result<Vec<Declaration>> {
        let scope = || within.has((FileColumn::Table, FileColumn::Path));
        let mut file = query();
        file.and_where(is_in(name))
            .and_where(scope())
            .and_where(declaration::is_kind(DeclarationColumn::Table, |kind| kind == Kind::File));
        let (path, own) = name.rsplit_once(':').unwrap_or(("", name));
        let selector = Selector::unescape(own);
        let read = |row: &Row| Declaration::read(row, 0);
        self.database.read(|on| {
            let files = rows(on, &file, read)?;
            if !files.is_empty() {
                return Ok(files);
            }
            let mut found = rows(on, named(path, own, &selector).and_where(scope()), read)?;
            if !path.is_empty() && found.iter().any(|one| one.selected_by(&selector)) {
                found.retain(|one| one.selected_by(&selector));
            }
            Ok(found)
        })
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
            .and_where(
                declaration::is_kind(DeclarationColumn::Table, |kind| kind == Kind::File).not(),
            )
            .and_where(declaration::is_kind(DeclarationColumn::Table, Kind::is_member).not())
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

    /// What is declared in `directory`, as declared, that nothing else uses nor names: no other uses anything
    /// called as it is, as which of two namesakes is meant may be for a system or a setting to say, and no other
    /// writes its name. Never files, modules, impls, fields, enum members, test code or what is in a file of
    /// tests, nor what is there as what holds it implements something: others ask for that.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub fn find_unused(&self, directory: &Directory) -> Result<Vec<Declaration>> {
        let own = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Id));
        let namesake = Alias::new("namesake").into_iden();
        let of = |column: DeclarationColumn| Expr::col((namesake.clone(), column.into_iden()));
        let by = || Expr::col((ReferenceColumn::Table, ReferenceColumn::By));
        let used = Query::select()
            .column((ReferenceColumn::Table, ReferenceColumn::Declaration))
            .from(ReferenceColumn::Table)
            .join_as(
                JoinType::InnerJoin,
                DeclarationColumn::Table,
                namesake.clone(),
                of(DeclarationColumn::Id)
                    .equals((ReferenceColumn::Table, ReferenceColumn::Declaration)),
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
        // Only what a reader may take away alone: not what is shown by what is in it, a module, or a part of
        // what holds it.
        let left_out = |kind: Kind| {
            Declaration::CONTAINERS.contains(&kind) || kind == Kind::Module || kind.is_member()
        };
        let is = |column: DeclarationColumn| Expr::col((DeclarationColumn::Table, column)).eq(true);
        let mut query = query();
        query
            .and_where(directory.has((FileColumn::Table, FileColumn::Path)))
            .and_where(declaration::is_kind(DeclarationColumn::Table, left_out).not())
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
        self.database.read(|on| row(on, &query, |row| row.get(0)))
    }

    /// Has what `graph` declares be all there is.
    pub(crate) fn replace(on: &Connection, graph: &Graph) -> Result<()> {
        clear(on, DeclarationColumn::Table)?;
        fill(on, DeclarationColumn::Table, Declaration::COLUMNS, Declaration::rows(graph))
    }
}
