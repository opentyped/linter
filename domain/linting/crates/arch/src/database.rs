use std::{path::Path, time::Duration};

use crate::{errors::classify, files};
use anyhow::{Context as _, Result};
use error::Kind;
use rusqlite::{Connection, OptionalExtension as _, TransactionBehavior};
use spec::{Lock, Stored};
use store::ProjectAccess::ReadOnly;

/// Shared with the index and workflow. Only `architecture_state` belongs to Stopslop.
pub const DATABASE: &str = "stopslop/stopslop.db";

const PATIENCE: Duration = Duration::from_mins(1);

/// A check never creates a database or imports a legacy file.
fn read(root: &Path, key: &str) -> Result<Option<String>> {
    let Some(connection) = store::open_existing_project(root, ReadOnly, PATIENCE)? else {
        return Ok(None);
    };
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

pub(crate) fn store<T: Stored>(
    root: &Path,
    record: &T,
    verify: impl FnOnce() -> Result<()>,
) -> Result<()> {
    save(root, T::FILE, &record.to_string(), verify).map_err(storage_error).context(DATABASE)
}

/// Serialize writers before schema creation and replace only the authorized record.
fn save(root: &Path, key: &str, content: &str, verify: impl FnOnce() -> Result<()>) -> Result<()> {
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
    // Waiting for the write transaction could have outlived the caller’s input.
    verify()?;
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
                "invalid architecture lock: restore valid pins or review and run `stopslop lock --update`",
            )
        } else {
            error
        }
    })
}

/// Only an absent database record permits falling back to the file.
pub(crate) fn load<T: Stored>(root: &Path) -> Result<Option<T>> {
    let record = read(root, T::FILE).map_err(storage_error).context(DATABASE)?;
    if let Some(text) = record {
        return stored(&text).context(DATABASE).map(Some);
    }
    files::text(root, T::FILE)
        .and_then(|text| text.as_deref().map(stored).transpose())
        .context(T::FILE)
}
