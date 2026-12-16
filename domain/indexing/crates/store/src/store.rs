use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, Once, PoisonError},
};

use anyhow::{Context as _, Result, ensure};
use rusqlite::{Connection, TransactionBehavior, ffi};
use sea_query::{SqliteQueryBuilder, Table};

use crate::models::origin::{self, Origin};

/// The tables.
const INIT: &str = include_str!("init.sql");

/// Those of what was read: made anew when that changes.
const TABLES: [&str; 5] = ["called", "used", "symbol", "file", "word"];

/// One, open.
pub struct Store {
    /// Where it is.
    pub(crate) path: PathBuf,
    connection: Mutex<Connection>,
}

/// Has every database that is opened from now on know vectors.
#[expect(unsafe_code, reason = "an extension that is built in is told of to SQLite by its address")]
fn vectors() -> Result<()> {
    static ONCE: Once = Once::new();
    type Start = unsafe extern "C" fn(
        *mut ffi::sqlite3,
        *mut *mut std::ffi::c_char,
        *const ffi::sqlite3_api_routines,
    ) -> std::ffi::c_int;
    let mut code = ffi::SQLITE_OK;
    ONCE.call_once(|| {
        let start = sqlite_vec::sqlite3_vec_init as *const ();
        // SAFETY: it is the start of the extension, which has this shape whatever its binding says.
        let start: Start = unsafe { std::mem::transmute(start) };
        // SAFETY: it stays as long as the program runs.
        code = unsafe { ffi::sqlite3_auto_extension(Some(start)) };
    });
    ensure!(code == ffi::SQLITE_OK, "SQLite takes no vectors: {code}");
    Ok(())
}

impl Store {
    /// Where it is, from the root of a repository.
    pub const FILE: &str = "arch/arch.db";

    /// Opens the one at `path`, made when it is not there.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub fn open(path: &Path) -> Result<Self> {
        vectors()?;
        let connection = Connection::open(path).with_context(|| path.display().to_string())?;
        // Several may read while one writes. What that takes beside the file goes with the last to close it.
        connection.pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let store = Self { path: path.to_owned(), connection: Mutex::new(connection) };
        store.write(|on| Ok(on.execute_batch(INIT)?))?;
        let tables = Origin { name: "tables", value: INIT.to_owned() };
        if !store.read(|on| origin::db::holds(on, &tables))? {
            store.write(|on| {
                for table in TABLES {
                    let drop = Table::drop().table(table).if_exists().build(SqliteQueryBuilder);
                    on.execute(&drop, [])?;
                }
                on.execute_batch(INIT)?;
                origin::db::keep(on, &tables)?;
                origin::db::keep(on, &Self::code(""))
            })?;
        }
        Ok(store)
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
