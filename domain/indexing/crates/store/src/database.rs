//! The one file the store is kept in: its tables, and who may read and write them when.

mod schema;
mod statement;

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anyhow::{Context as _, Result};
use error::Error;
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
        // Several may read while one writes. What that takes beside the file goes with the last to close it.
        connection
            .pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))
            .map_err(database_error)?;
        connection.pragma_update(None, "foreign_keys", true).map_err(database_error)?;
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
        self.connection().execute("vacuum into ?1", [path]).map_err(database_error)?;
        Ok(())
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // Who failed in the middle of a change has not made it.
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has `change` made as a whole, or not at all. What a row refers to is looked for when it is made: a table
    /// may be emptied or filled before those that refer to it.
    pub(crate) fn write(&self, change: impl FnOnce(&Connection) -> Result<()>) -> Result<()> {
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

/// Classify `SQLite` failures while keeping driver diagnostics in the private source chain.
#[must_use]
pub fn database_error(error: impl Into<anyhow::Error>) -> anyhow::Error {
    let error = error.into();
    if error.is::<Error>() {
        return error;
    }
    let Some(driver) = error.downcast_ref::<rusqlite::Error>() else {
        return error;
    };
    classify(driver).caused_by(error.reallocate_into_boxed_dyn_error_without_backtrace()).into()
}

fn classify(driver: &rusqlite::Error) -> Error {
    use rusqlite::{ErrorCode, ffi};

    if matches!(driver, rusqlite::Error::QueryReturnedNoRows) {
        return Error::not_found("not found");
    }
    match driver.sqlite_error().map(|error| error.extended_code) {
        Some(
            ffi::SQLITE_CONSTRAINT_UNIQUE
            | ffi::SQLITE_CONSTRAINT_PRIMARYKEY
            | ffi::SQLITE_CONSTRAINT_ROWID,
        ) => Error::already_exists("already exists"),
        Some(ffi::SQLITE_CONSTRAINT_FOREIGNKEY) => {
            Error::failed_precondition("refers to a missing or kept row")
        }
        Some(
            ffi::SQLITE_CONSTRAINT_CHECK
            | ffi::SQLITE_CONSTRAINT_NOTNULL
            | ffi::SQLITE_CONSTRAINT_DATATYPE,
        ) => Error::invalid_argument("a value failed its check"),
        Some(ffi::SQLITE_BUSY_SNAPSHOT) => Error::aborted("a concurrent change won, try again"),
        _ => match driver.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => {
                Error::unavailable("project database is busy, retry later")
            }
            Some(ErrorCode::PermissionDenied | ErrorCode::ReadOnly) => {
                Error::permission_denied("project database access denied")
            }
            Some(ErrorCode::CannotOpen) => Error::unavailable("project database unavailable"),
            _ => Error::internal("project database failed"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, database_error};
    use error::Kind;
    use rusqlite::{Error as DriverError, ffi};

    #[test]
    fn database_failures_keep_the_driver_private() -> anyhow::Result<()> {
        for (code, expected) in [
            (ffi::SQLITE_CONSTRAINT_UNIQUE, Kind::AlreadyExists),
            (ffi::SQLITE_CONSTRAINT_PRIMARYKEY, Kind::AlreadyExists),
            (ffi::SQLITE_CONSTRAINT_ROWID, Kind::AlreadyExists),
            (ffi::SQLITE_CONSTRAINT_FOREIGNKEY, Kind::FailedPrecondition),
            (ffi::SQLITE_CONSTRAINT_CHECK, Kind::InvalidArgument),
            (ffi::SQLITE_CONSTRAINT_NOTNULL, Kind::InvalidArgument),
            (ffi::SQLITE_CONSTRAINT_DATATYPE, Kind::InvalidArgument),
            (ffi::SQLITE_BUSY_SNAPSHOT, Kind::Aborted),
            (ffi::SQLITE_BUSY, Kind::Unavailable),
            (ffi::SQLITE_LOCKED_SHAREDCACHE, Kind::Unavailable),
            (ffi::SQLITE_CANTOPEN, Kind::Unavailable),
            (ffi::SQLITE_READONLY, Kind::PermissionDenied),
            (ffi::SQLITE_PERM, Kind::PermissionDenied),
            (ffi::SQLITE_CONSTRAINT, Kind::Internal),
            (ffi::SQLITE_CORRUPT, Kind::Internal),
        ] {
            let driver = DriverError::SqliteFailure(
                ffi::Error::new(code),
                Some("private: database is locked".into()),
            );
            let failure = Error::from(database_error(driver));
            assert_eq!(failure.kind, expected, "SQLite code {code}");
            assert_eq!(
                failure
                    .find::<DriverError>()
                    .and_then(DriverError::sqlite_error)
                    .map(|e| e.extended_code),
                Some(code)
            );
            assert!(!serde_json::to_string(&failure)?.contains("private"));
        }
        Ok(())
    }

    #[test]
    fn transaction_errors_keep_the_callers_classification() {
        let source = anyhow::Error::new(DriverError::QueryReturnedNoRows)
            .context(Error::failed_precondition("missing dependency"));
        let failure = Error::from(database_error(source));
        assert_eq!(failure.kind, Kind::FailedPrecondition);
        assert_eq!(failure.message, "missing dependency");

        let unrelated = database_error(std::io::Error::other("private"));
        assert!(unrelated.is::<std::io::Error>());
    }

    #[test]
    fn missing_rows_keep_their_kind_through_context() {
        let source = anyhow::Error::new(DriverError::QueryReturnedNoRows).context("private query");
        let failure = Error::from(database_error(database_error(source)));
        assert_eq!(failure.kind, Kind::NotFound);
        assert!(matches!(failure.find::<DriverError>(), Some(DriverError::QueryReturnedNoRows)));
        assert!(!failure.message.contains("private"));
    }
}
