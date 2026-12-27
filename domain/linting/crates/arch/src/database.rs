use std::{fs, io::ErrorKind, path::Path, time::Duration};

use crate::errors::classify;
use anyhow::{Context as _, Result};
use error::Kind;
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, TransactionBehavior};
use spec::{Lock, Stored};

/// Shared with the index and workflow. Only `architecture_state` belongs to the linter.
pub const DATABASE: &str = "arch/arch.db";

const PATIENCE: Duration = Duration::from_mins(1);

/// A check never creates a database or imports a legacy file.
pub(crate) fn read(root: &Path, key: &str) -> Result<Option<String>> {
    let path = root.join(DATABASE);
    if store::local::inspect(&root.join("arch"))?.is_none() {
        return Ok(None);
    }
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(PATIENCE)?;
    store::check_database(&connection)?;
    lookup(&connection, key)
}

fn lookup(connection: &Connection, key: &str) -> Result<Option<String>> {
    let present = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'architecture_state')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if !present {
        return Ok(None);
    }
    Ok(connection
        .query_row("SELECT content FROM architecture_state WHERE path = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?)
}

/// Serialize writers before schema creation and replace only the authorized record.
pub(crate) fn save(root: &Path, key: &str, content: &str) -> Result<()> {
    store::local::prepare(&root.join("arch"))?;
    let mut connection = Connection::open(root.join(DATABASE))?;
    connection.busy_timeout(PATIENCE)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    store::check_database(&transaction)?;
    transaction.execute(
        "CREATE TABLE IF NOT EXISTS architecture_state (
            path TEXT PRIMARY KEY NOT NULL, content TEXT NOT NULL
        ) STRICT",
        [],
    )?;
    transaction.execute(
        "INSERT INTO architecture_state(path, content) VALUES (?1, ?2)
         ON CONFLICT(path) DO UPDATE SET content = excluded.content",
        [key, content],
    )?;
    Ok(transaction.commit()?)
}

pub(crate) fn storage_error(error: anyhow::Error) -> anyhow::Error {
    classify(
        store::database_error(error),
        Kind::Internal,
        "cannot access the architecture database",
    )
}

fn stored<T: Stored>(text: &str) -> Result<T> {
    text.parse().map_err(|error| {
        if T::FILE == Lock::FILE {
            classify(
                error,
                Kind::FailedPrecondition,
                "invalid architecture lock: run `linter lock`",
            )
        } else {
            error
        }
    })
}

/// Read the record and the path to report when it no longer agrees with the code.
pub(crate) fn read_with_path<T: Stored>(root: &Path) -> Result<Option<(T, &'static str)>> {
    match read(root, T::FILE).map_err(storage_error).context(DATABASE)? {
        Some(text) => Ok(Some((stored::<T>(&text).context(DATABASE)?, DATABASE))),
        None => legacy::<T>(root),
    }
}

fn legacy<T: Stored>(root: &Path) -> Result<Option<(T, &'static str)>> {
    match fs::read_to_string(root.join(T::FILE)) {
        Ok(text) => Ok(Some((stored::<T>(&text)?, T::FILE))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(classify(error.into(), Kind::FailedPrecondition, T::FILE)),
    }
}
