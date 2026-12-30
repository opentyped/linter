use crate::{
    Schema,
    database::{self, ProjectAccess::ReadWrite, open_existing_project},
    database_error,
};
use anyhow::Result;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path, time::Duration};
use utoipa::ToSchema;

const RETAIN: i64 = 5000;
pub(super) const TIMEOUT: Duration = Duration::from_millis(150);

/// Public metadata from an event and its enclosing spans.
#[derive(Serialize, ToSchema)]
#[schema(as = LogEntry)]
pub struct Entry {
    /// Database cursor, increasing across processes.
    pub id: i64,
    /// Unix milliseconds at emission.
    pub at: i64,
    /// Lowercase tracing severity.
    pub level: String,
    /// Event category.
    pub target: String,
    /// Public summary, when supplied.
    pub message: Option<String>,
    /// Public event and span attributes.
    pub fields: BTreeMap<String, String>,
    /// Related workflow run.
    pub run_id: Option<String>,
    /// Related assignment within a run.
    pub assignment_id: Option<String>,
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
    tx.execute("DELETE FROM log WHERE id <= (SELECT max(id) - ?1 FROM log)", [RETAIN])
        .map_err(database_error)?;
    tx.commit().map_err(database_error)
}

fn insert(db: &Connection, entries: &[Entry]) -> Result<()> {
    let mut statement = db.prepare(
        "INSERT INTO log (at, level, target, message, fields, run_id, assignment_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for entry in entries {
        statement.execute(params![
            entry.at,
            entry.level,
            entry.target,
            entry.message,
            serde_json::to_string(&entry.fields)?,
            entry.run_id,
            entry.assignment_id,
        ])?;
    }
    Ok(())
}
