use std::{path::Path, time::Duration};

use anyhow::Result;
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, TransactionBehavior};

/// Shared with the index and workflow. Only `architecture_state` belongs to the linter.
pub const DATABASE: &str = "arch/arch.db";

const PATIENCE: Duration = Duration::from_mins(1);

/// A check never creates a database or imports a legacy file.
pub(crate) fn read(root: &Path, key: &str) -> Result<Option<String>> {
    let path = root.join(DATABASE);
    if !path.try_exists()? {
        return Ok(None);
    }
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(PATIENCE)?;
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
    store::Store::prepare(&root.join("arch"))?;
    let mut connection = Connection::open(root.join(DATABASE))?;
    connection.busy_timeout(PATIENCE)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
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
