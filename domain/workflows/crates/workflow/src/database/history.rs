//! Frozen runs own the data. A missing summary is a cache miss, never a missing run.
use crate::Run;
use crate::schema;
use anyhow::{Context as _, Result, ensure};
use error::Error;
use rusqlite::{Connection, OptionalExtension as _, Transaction, TransactionBehavior, params};
use store::database_error as storage;

/// Run picker entry, independent of later edits to workflow definitions.
pub struct RunSummary {
    /// Repository-local run number.
    pub id: i64,
    /// Original workflow name.
    pub name: String,
    /// Current assignment status or complete.
    pub status: String,
}

pub(super) fn read_run(db: &Connection, id: Option<i64>) -> Result<Run> {
    let snapshot = |r: &rusqlite::Row<'_>| Ok((r.get(0)?, r.get::<_, String>(1)?));
    let (key, text) = match id {
        Some(id) => db.query_row("SELECT id,content FROM workflow_run WHERE id=?1", [id], snapshot),
        None => db.query_row(
            "SELECT id,content FROM workflow_run ORDER BY id DESC LIMIT 1",
            [],
            snapshot,
        ),
    }
    .optional()
    .map_err(storage)?
    .context(Error::not_found("no such run, use workflow_start"))?;
    decode_run(key, &text)
}

fn decode_run(key: i64, text: &str) -> Result<Run> {
    let mut run: Run = serde_json::from_str(text)?;
    ensure!(
        run.id == key && run.items.iter().enumerate().all(|(i, item)| item.position == i + 1),
        Error::internal("invalid stored workflow run")
    );
    run.restore_operations();
    Ok(run)
}

pub(super) fn store(db: &Transaction<'_>, run: &Run) -> Result<()> {
    let count = db
        .execute(
            "UPDATE workflow_run SET content=?1 WHERE id=?2",
            params![serde_json::to_string(run)?, run.id],
        )
        .map_err(storage)?;
    ensure!(count == 1, Error::aborted("run changed, refresh workflow_status"));
    if !schema::indexed(db)? {
        schema::install(db)?;
    }
    record(db, run)
}

fn record(tx: &Transaction<'_>, run: &Run) -> Result<()> {
    let status = run.current().map_or("complete", |item| item.status.as_str());
    tx.execute(
        "INSERT INTO workflow_progress(id,name,status) VALUES(?1,?2,?3)",
        params![run.id, run.name, status],
    )
    .map_err(storage)?;
    Ok(())
}

pub(super) fn list(db: &Connection) -> Result<Vec<RunSummary>> {
    if schema::indexed(db)?
        && let Some(rows) = cached(db)?
    {
        return Ok(rows);
    }
    // Another process may have filled the missing entries while we waited for the lock.
    let tx = Transaction::new_unchecked(db, TransactionBehavior::Immediate).map_err(storage)?;
    schema::install(&tx)?;
    for id in missing(&tx)? {
        record(&tx, &read_run(&tx, Some(id))?)?;
    }
    let rows = cached(&tx)?.context(Error::internal("incomplete workflow history"))?;
    tx.commit().map_err(storage)?;
    Ok(rows)
}

fn missing(db: &Connection) -> Result<Vec<i64>> {
    let mut query = db
        .prepare("SELECT id FROM workflow_run WHERE id NOT IN (SELECT id FROM workflow_progress)")
        .map_err(storage)?;
    query
        .query_map([], |row| row.get(0))
        .map_err(storage)?
        .collect::<rusqlite::Result<_>>()
        .map_err(storage)
}

fn cached(db: &Connection) -> Result<Option<Vec<RunSummary>>> {
    let mut query = db
        .prepare(
            "SELECT r.id, p.name, p.status FROM workflow_run r
        LEFT JOIN workflow_progress p ON r.id=p.id ORDER BY r.id DESC",
        )
        .map_err(storage)?;
    let mut rows = query.query([]).map_err(storage)?;
    let mut result = Vec::new();
    while let Some(row) = rows.next().map_err(storage)? {
        let Some(name) = row.get(1).map_err(storage)? else { return Ok(None) };
        result.push(RunSummary {
            id: row.get(0).map_err(storage)?,
            name,
            status: row.get(2).map_err(storage)?,
        });
    }
    Ok(Some(result))
}
