//! The one file the store is kept in: its tables, and who may read and write them when.

mod schema;
mod statement;

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anyhow::{Context as _, Result};
use rusqlite::{
    Connection, TransactionBehavior,
    auto_extension::{RawAutoExtension, register_auto_extension},
};

pub(crate) use statement::{clear, fill, line, row, rows, run};

/// How long it is waited for another program that writes.
const PATIENCE: Duration = Duration::from_mins(1);

/// A file of tables, open: several read while one writes.
pub(crate) struct Database {
    connection: Mutex<Connection>,
}

/// Has every database that is opened from now on know vectors: to say it again changes nothing.
#[expect(unsafe_code, reason = "an extension that is built in is told of to SQLite by its address")]
fn register_vectors() -> Result<()> {
    let start = sqlite_vec::sqlite3_vec_init as *const ();
    // SAFETY: it is the start of the extension, which has this shape whatever its binding says.
    let start: RawAutoExtension = unsafe { std::mem::transmute(start) };
    // SAFETY: it stays as long as the program runs.
    unsafe { register_auto_extension(start) }?;
    Ok(())
}

impl Database {
    /// Opens the one at `path`, made when it is not there, with the tables as `schema.sql` makes them.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub(crate) fn open(path: &Path) -> Result<Self> {
        register_vectors()?;
        let connection = Connection::open(path).with_context(|| path.display().to_string())?;
        connection.busy_timeout(PATIENCE)?;
        // Several may read while one writes. What that takes beside the file goes with the last to close it.
        connection.pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        let database = Self { connection: Mutex::new(connection) };
        // Who only reads waits for nobody who writes.
        if !database.read(schema::is_current)? {
            // Another may have made them meanwhile.
            database
                .write(|on| if schema::is_current(on)? { Ok(()) } else { schema::remake(on) })?;
        }
        Ok(database)
    }

    /// Writes all of it, as it is now, to a new file at `path`: whoever else has it open.
    ///
    /// # Errors
    ///
    /// When there is one already, or it cannot be written.
    pub(crate) fn copy(&self, path: &Path) -> Result<()> {
        let path = path.to_str().with_context(|| format!("{} is not UTF-8", path.display()))?;
        // It is one state of the file by itself, and is refused inside a transaction.
        self.connection().execute("vacuum into ?1", [path])?;
        Ok(())
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // Who failed in the middle of a change has not made it.
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has `change` made as a whole, or not at all. What a row refers to is looked for when it is made: a table
    /// may be emptied or filled before those that refer to it.
    pub(crate) fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
        let mut connection = self.connection();
        let on = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        on.pragma_update(None, "defer_foreign_keys", true)?;
        change(&on)?;
        on.commit()?;
        drop(connection);
        Ok(())
    }

    /// What `ask` finds, of one state of the file: a change made meanwhile is all in it, or none of it.
    pub(crate) fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let mut connection = self.connection();
        let on = connection.transaction_with_behavior(TransactionBehavior::Deferred)?;
        let found = ask(&on)?;
        on.commit()?;
        drop(connection);
        Ok(found)
    }
}
