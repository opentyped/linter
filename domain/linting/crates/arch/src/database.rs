use std::{fs, io::ErrorKind, path::Path, time::Duration};

use crate::errors::classify;
use anyhow::{Context as _, Result};
use error::Kind;
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, TransactionBehavior};
use spec::{Lock, Stored};

/// Shared with the index and workflow. Only `architecture_state` belongs to Stopslop.
pub const DATABASE: &str = "stopslop/stopslop.db";

const PATIENCE: Duration = Duration::from_mins(1);

/// A check never creates a database or imports a legacy file.
fn read(root: &Path, key: &str) -> Result<Option<String>> {
    let path = root.join(DATABASE);
    if store::local::inspect(&root.join("stopslop"))?.is_none() {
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
    let legacy = key.replace("stopslop", "arch");
    Ok(connection
        .query_row("SELECT content FROM architecture_state WHERE path IN (?1, ?2) ORDER BY path = ?1 DESC LIMIT 1", [key, &legacy], |row| {
            row.get(0)
        })
        .optional()?)
}

/// Serialize writers before schema creation and replace only the authorized record.
pub(crate) fn save(root: &Path, key: &str, content: &str) -> Result<()> {
    store::local::prepare(&root.join("stopslop"))?;
    let mut connection = Connection::open(root.join(DATABASE))?;
    connection.busy_timeout(PATIENCE)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    store::check_database(&transaction)?;
    transaction.execute_batch(store::Schema::Architecture.sql()?)?;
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
                "invalid architecture lock: run `stopslop lock`",
            )
        } else {
            error
        }
    })
}

/// Only an absent database record permits falling back to the file.
pub(crate) fn load<T: Stored>(root: &Path) -> Result<Option<T>> {
    if let Some(text) = read(root, T::FILE).map_err(storage_error).context(DATABASE)? {
        return stored(&text).context(DATABASE).map(Some);
    }
    match fs::read_to_string(root.join(T::FILE)) {
        Ok(text) => stored(&text).map(Some),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(classify(error.into(), Kind::FailedPrecondition, T::FILE)),
    }
}
