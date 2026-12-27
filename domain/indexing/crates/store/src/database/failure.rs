use error::Error;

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

pub(super) fn copy_error(cause: std::io::Error) -> anyhow::Error {
    use std::io::ErrorKind;
    let public = match cause.kind() {
        ErrorKind::AlreadyExists => Error::already_exists("database destination already exists"),
        ErrorKind::PermissionDenied => Error::permission_denied("cannot write database copy"),
        ErrorKind::NotFound => Error::not_found("database destination directory is missing"),
        _ => Error::unavailable("cannot publish database copy"),
    };
    anyhow::Error::new(cause).context(public)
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
