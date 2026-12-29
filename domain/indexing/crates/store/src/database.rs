//! The one file the store is kept in: its tables, and who may read and write them when.

mod failure;
mod legacy;
mod ownership;
pub(crate) mod path;
mod schema;
mod statement;
mod tables;

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anyhow::{Context as _, Result};
use rusqlite::{
    Connection, OpenFlags, TransactionBehavior,
    auto_extension::{RawAutoExtension, register_auto_extension},
};

pub use failure::database_error;
pub(crate) use ownership::{ANNOTATION, DOCUMENTS, START_LINE, TEMPLATES};
pub use ownership::{WORKFLOW_DEFINITION, WORKFLOW_ID, check_database};
pub(crate) use statement::{clear, fill, line, row, rows, run};

/// How long it is waited for another program that writes.
const PATIENCE: Duration = Duration::from_mins(1);

const FOREIGN_KEYS: &str = "foreign_keys";

/// Validate links inside the same transaction that writes the document or annotation.
pub(crate) fn require_run(db: &Connection, id: i64) -> Result<()> {
    let found = db
        .prepare("SELECT 1 FROM workflow_run WHERE id = ?1")
        .map_err(database_error)?
        .exists([id])
        .map_err(database_error)?;
    anyhow::ensure!(
        found,
        error::Error::not_found(format!("workflow run {id} not found"))
            .field(WORKFLOW_ID, "unknown run")
    );
    Ok(())
}

/// Open existing project state without creating or refreshing a code index.
pub(crate) fn project(root: &Path, write: bool) -> Result<Option<Connection>> {
    open_project(root, write, PATIENCE)
}

pub(crate) fn open_project(
    root: &Path,
    write: bool,
    timeout: Duration,
) -> Result<Option<Connection>> {
    let directory = root.join("stopslop");
    let path = directory.join(path::FILE);
    if crate::local::inspect(&directory)?.is_none() {
        return Ok(None);
    }
    let flags =
        if write { OpenFlags::SQLITE_OPEN_READ_WRITE } else { OpenFlags::SQLITE_OPEN_READ_ONLY };
    let db = Connection::open_with_flags(path, flags).map_err(database_error)?;
    db.busy_timeout(timeout).map_err(database_error)?;
    check_database(&db)?;
    db.pragma_update(None, FOREIGN_KEYS, true).map_err(database_error)?;
    Ok(Some(db))
}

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
    unsafe { register_auto_extension(start) }.map_err(database_error)?;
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
        let connection = Connection::open(path)
            .map_err(database_error)
            .with_context(|| path.display().to_string())?;
        connection.busy_timeout(PATIENCE).map_err(database_error)?;
        check_database(&connection)?;
        // Several may read while one writes. What that takes beside the file goes with the last to close it.
        connection
            .pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))
            .map_err(database_error)?;
        connection.pragma_update(None, FOREIGN_KEYS, true).map_err(database_error)?;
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
        let directory = path.parent().context("missing database destination directory")?;
        let draft = tempfile::NamedTempFile::new_in(directory).map_err(failure::copy_error)?;
        let target = draft.path().to_str().context("database destination is not UTF-8")?;
        // VACUUM can leave a partial file on failure. Only publish the completed snapshot.
        self.connection().execute("vacuum into ?1", [target]).map_err(database_error)?;
        draft.persist_noclobber(path).map_err(|e| failure::copy_error(e.error))?;
        Ok(())
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // Who failed in the middle of a change has not made it.
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Recheck ownership under the write lock. The schema may have changed since open.
    pub(crate) fn replace_index(
        &self,
        replace: impl FnOnce(&Connection) -> Result<()>,
    ) -> Result<()> {
        self.write(|on| {
            tables::check_refresh(on)?;
            replace(on)
        })
    }

    /// Has `change` made as a whole, or not at all. What a row refers to is looked for when it is made: a table
    /// may be emptied or filled before those that refer to it.
    fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
        self.transaction(TransactionBehavior::Immediate, |on| {
            on.pragma_update(None, "defer_foreign_keys", true)?;
            change(on)
        })
    }

    /// Run a query against a single snapshot.
    pub(crate) fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        self.transaction(TransactionBehavior::Deferred, ask)
    }

    fn transaction<T>(
        &self,
        behavior: TransactionBehavior,
        operation: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        let mut connection = self.connection();
        let tx = connection.transaction_with_behavior(behavior).map_err(database_error)?;
        let result = operation(&tx).map_err(database_error)?;
        tx.commit().map_err(database_error)?;
        drop(connection);
        Ok(result)
    }
}
