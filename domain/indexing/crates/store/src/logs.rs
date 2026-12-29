//! A bounded history shared by local CLI, MCP and UI processes. Never stores request bodies.
use crate::database::{
    self,
    ProjectAccess::{ReadOnly, ReadWrite},
    open_existing_project,
};
use crate::{Schema, database_error};
use anyhow::Result;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;
use std::{path::Path, time::Duration};
use utoipa::ToSchema;

const RETAIN: i64 = 5000;
const TIMEOUT: Duration = Duration::from_millis(150);

/// Public metadata from one completed operation.
#[derive(Serialize, ToSchema)]
#[schema(as = Activity)]
pub struct Entry {
    /// Database cursor, increasing across processes.
    pub id: i64,
    /// Completion time in Unix milliseconds.
    pub timestamp_ms: i64,
    /// Elapsed time measured with the process's monotonic clock.
    pub duration_ms: i64,
    /// Client that issued the operation.
    pub origin: String,
    /// Registered operation or command name, without arguments.
    pub operation: String,
    /// Related run, when known.
    pub workflow_id: Option<i64>,
    /// Checklist position acted on, when known.
    pub position: Option<i64>,
    /// Public classification only. Absent for successful operations.
    pub error_kind: Option<String>,
}

/// Persist one batch for an existing project. Never create a database for a log message.
///
/// # Errors
/// The database is unavailable, busy or malformed.
pub fn append(root: &Path, entries: &[Entry]) -> Result<()> {
    let Some(mut db) = open_existing_project(root, ReadWrite, TIMEOUT)? else { return Ok(()) };
    let tx =
        db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(database_error)?;
    tx.execute_batch(Schema::Logs.sql()?).map_err(database_error)?;
    database::check_logs(&tx).map_err(database_error)?;
    insert(&tx, entries).map_err(database_error)?;
    tx.execute(
        "DELETE FROM activity_log WHERE id <= (SELECT max(id) - ?1 FROM activity_log)",
        [RETAIN],
    )
    .map_err(database_error)?;
    tx.commit().map_err(database_error)
}

fn insert(db: &Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let mut statement = db.prepare(
        "INSERT INTO activity_log
            (timestamp_ms, duration_ms, origin, operation, workflow_id, position, error_kind)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for entry in entries {
        entry.insert(&mut statement)?;
    }
    Ok(())
}

/// Latest events first, optionally before an exclusive cursor. Reads do not install tables.
///
/// # Errors
/// Project storage could not be opened or read.
pub fn list(root: &Path, before: Option<i64>) -> Result<Vec<Entry>> {
    let Some(db) = open_existing_project(root, ReadOnly, TIMEOUT)? else { return Ok(Vec::new()) };
    if !db.table_exists(Some(rusqlite::MAIN_DB), c"activity_log").map_err(database_error)? {
        return Ok(Vec::new());
    }
    page(&db, before.unwrap_or(i64::MAX)).map_err(database_error)
}

fn page(db: &Connection, before: i64) -> rusqlite::Result<Vec<Entry>> {
    let mut query = db.prepare(
        "SELECT id, timestamp_ms, duration_ms, origin, operation, workflow_id, position, error_kind
           FROM activity_log WHERE id < ?1 ORDER BY id DESC LIMIT 50",
    )?;
    query.query_map([before], Entry::read)?.collect()
}

impl Entry {
    fn insert(&self, statement: &mut rusqlite::Statement<'_>) -> rusqlite::Result<usize> {
        statement.execute(params![
            self.timestamp_ms,
            self.duration_ms,
            self.origin,
            self.operation,
            self.workflow_id,
            self.position,
            self.error_kind,
        ])
    }

    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            timestamp_ms: row.get(1)?,
            duration_ms: row.get(2)?,
            origin: row.get(3)?,
            operation: row.get(4)?,
            workflow_id: row.get(5)?,
            position: row.get(6)?,
            error_kind: row.get(7)?,
        })
    }
}
