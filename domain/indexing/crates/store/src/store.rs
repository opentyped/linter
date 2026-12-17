use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anyhow::{Context as _, Result};
use rusqlite::{
    Connection, TransactionBehavior,
    auto_extension::{RawAutoExtension, register_auto_extension},
};
use sea_query::{Query, SqliteQueryBuilder, Table};
use sha2::{Digest as _, Sha256};

use crate::{
    models::origin::{self, Origin},
    query::run,
};

/// The tables.
const INIT: &str = include_str!("init.sql");

/// The tables of what somebody said, or took time to work out. What is in the others can be read again.
const KEPT: [&str; 2] = ["meaning", "note"];

/// The tables there are, as `init.sql` makes them: what is of others first.
fn tables() -> impl Iterator<Item = &'static str> {
    let starts = ["create table if not exists ", "create virtual table if not exists "];
    INIT.lines().rev().filter_map(move |line| {
        let rest = starts.iter().find_map(|start| line.strip_prefix(start))?;
        rest.split(['(', ' ']).next()
    })
}

/// Has the tables made as they are now. What is kept comes along, as far as there is still a column for it.
fn renew(on: &Connection) -> Result<()> {
    let aside = |table: &str| format!("{table}_before");
    let mut kept = Vec::new();
    for table in tables() {
        let was = columns(on, table)?;
        if KEPT.contains(&table) && !was.is_empty() {
            on.execute(
                &format!("create temp table {} as select * from {table}", aside(table)),
                [],
            )?;
            kept.push((table, was));
        }
        on.execute(&Table::drop().table(table).if_exists().build(SqliteQueryBuilder), [])?;
    }
    on.execute_batch(INIT)?;
    for (table, mut both) in kept {
        let is = columns(on, table)?;
        both.retain(|column| is.contains(column));
        let mut from = Query::select();
        from.columns(both.clone()).from(aside(table));
        let mut back = Query::insert();
        back.into_table(table).columns(both).select_from(from)?;
        run(on, &back)?;
        on.execute(&Table::drop().table(aside(table)).build(SqliteQueryBuilder), [])?;
    }
    Ok(())
}

/// What the columns of `table` are called: none when it is not there.
fn columns(on: &Connection, table: &str) -> Result<Vec<String>> {
    let mut query = on.prepare("select name from pragma_table_info(?1)")?;
    Ok(query.query_map([table], |row| row.get(0))?.collect::<Result<_, _>>()?)
}

/// Where `SQLite` keeps which tables there are.
const VERSION: &str = "user_version";

/// How long it is waited for another program that writes.
const PATIENCE: Duration = Duration::from_mins(1);

/// What says which tables there are: another when `init.sql` is.
fn version() -> i32 {
    let [a, b, c, d, ..] = <[u8; 32]>::from(Sha256::digest(INIT));
    i32::from_be_bytes([a, b, c, d])
}

/// One, open.
pub struct Store {
    /// Where it is.
    pub(crate) path: PathBuf,
    connection: Mutex<Connection>,
}

/// Has every database that is opened from now on know vectors: to say it again changes nothing.
#[expect(unsafe_code, reason = "an extension that is built in is told of to SQLite by its address")]
fn vectors() -> Result<()> {
    let start = sqlite_vec::sqlite3_vec_init as *const ();
    // SAFETY: it is the start of the extension, which has this shape whatever its binding says.
    let start: RawAutoExtension = unsafe { std::mem::transmute(start) };
    // SAFETY: it stays as long as the program runs.
    unsafe { register_auto_extension(start) }?;
    Ok(())
}

impl Store {
    /// What it is called, in the directory it is kept in.
    pub const FILE: &str = "arch.db";

    /// Opens the one at `path`, made when it is not there.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub fn open(path: &Path) -> Result<Self> {
        vectors()?;
        let connection = Connection::open(path).with_context(|| path.display().to_string())?;
        connection.busy_timeout(PATIENCE)?;
        // Several may read while one writes. What that takes beside the file goes with the last to close it.
        connection.pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let store = Self { path: path.to_owned(), connection: Mutex::new(connection) };
        let (own, is) = (version(), |on: &Connection| -> Result<i32> {
            Ok(on.pragma_query_value(None, VERSION, |row| row.get(0))?)
        });
        // Who only reads waits for nobody who writes.
        if store.read(is)? != own {
            store.write(|on| {
                // Another may have made them meanwhile.
                if is(on)? == own {
                    return Ok(());
                }
                renew(on)?;
                origin::db::keep(on, &Self::code(""))?;
                Ok(on.pragma_update(None, VERSION, own)?)
            })?;
        }
        Ok(store)
    }

    /// Writes all of it, as it is now, to a new file at `path`: whoever else has it open.
    ///
    /// # Errors
    ///
    /// When there is one already, or it cannot be written.
    pub fn copy(&self, path: &Path) -> Result<()> {
        let path = path.to_str().with_context(|| format!("{} is not UTF-8", path.display()))?;
        self.read(|on| Ok(on.execute("vacuum into ?1", [path]).map(drop)?))
    }

    /// The code it was made from, as `stamp` says it was.
    pub(crate) fn code(stamp: &str) -> Origin {
        Origin { name: "code", value: stamp.to_owned() }
    }

    /// Whether it has what was read of the code as `stamp` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, stamp: &str) -> Result<bool> {
        self.read(|on| origin::db::holds(on, &Self::code(stamp)))
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // Who failed in the middle of a change has not made it.
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has `change` made as a whole, or not at all.
    pub(crate) fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
        let mut connection = self.connection();
        let on = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        change(&on)?;
        on.commit()?;
        drop(connection);
        Ok(())
    }

    /// What `ask` finds.
    pub(crate) fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        ask(&self.connection())
    }
}
