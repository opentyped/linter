//! Frozen runs own the data. A missing summary is a cache miss, never a missing run.
use crate::Run;
use crate::refusals::Refusal;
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

const REVIEW_INTERVAL: i64 = 5;

/// Suggest a review only after completed implementation work. Compute it after
/// freezing the run so a later review can clear the suggestion without a rewrite.
pub(super) fn suggest(db: &Connection, run: &mut Run) -> Result<()> {
    let implemented = run
        .items
        .iter()
        .any(|item| item.task.id == "change/implementation" && item.status == "done");
    if run.mode != "full" || run.current().is_some() || !implemented {
        return Ok(());
    }
    if schema::initialized(db)? && schema::indexed(db)? && review_due(db, run.id)? {
        run.next_workflow = Some("packages".into());
    }
    Ok(())
}

fn review_due(db: &Connection, through: i64) -> Result<bool> {
    let available = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM workflow_definition WHERE kind='workflow' AND id='packages')",
        [], |row| row.get::<_, bool>(0),
    ).map_err(storage)?;
    if !available {
        return Ok(false);
    }
    // An active review already covers the preceding changes. Plans and skipped
    // implementation steps do not count toward the next review.
    let mut recent = db
        .prepare(
            "SELECT p.name FROM workflow_progress p JOIN workflow_run r ON p.id = r.id
         WHERE (p.name = 'packages' OR (p.status = 'complete' AND p.id <= ?1))
           AND json_extract(r.content, '$.mode') = 'full'
           AND (p.name = 'packages' OR EXISTS (
             SELECT 1 FROM json_each(r.content, '$.items') i
             WHERE json_extract(i.value, '$.task.id') = 'change/implementation'
               AND json_extract(i.value, '$.status') = 'done'
           ))
         ORDER BY p.id DESC LIMIT ?2",
        )
        .map_err(storage)?;
    let mut rows = recent.query(params![through, REVIEW_INTERVAL]).map_err(storage)?;
    for _ in 0..REVIEW_INTERVAL {
        let Some(row) = rows.next().map_err(storage)? else { return Ok(false) };
        if row.get::<_, String>(0).map_err(storage)? == "packages" {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn read_run(db: &Connection, id: Option<i64>) -> Result<Run> {
    ensure!(id.is_none_or(|n| n > 0), crate::refusals::invalid_run_id("run"));
    match snapshot(db, id)? {
        Some((key, text)) => decode_run(key, &text),
        None => Err(Error::from(missing_run(db, id)?).into()),
    }
}

fn snapshot(db: &Connection, id: Option<i64>) -> Result<Option<(i64, String)>> {
    let row = |r: &rusqlite::Row<'_>| Ok((r.get(0)?, r.get::<_, String>(1)?));
    match id {
        Some(id) => db.query_row("SELECT id,content FROM workflow_run WHERE id=?1", [id], row),
        None => {
            db.query_row("SELECT id,content FROM workflow_run ORDER BY id DESC LIMIT 1", [], row)
        }
    }
    .optional()
    .map_err(storage)
}

fn missing_run(db: &Connection, id: Option<i64>) -> Result<Refusal> {
    let Some(run) = id else { return Ok(Refusal::EmptyHistory) };
    let latest =
        db.query_row("SELECT max(id) FROM workflow_run", [], |row| row.get(0)).map_err(storage)?;
    Ok(Refusal::MissingRun { run, latest })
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

// A diagnostic must not repair summaries or require write access to old databases.
pub(super) fn pending_setup(db: &Connection) -> Result<Option<i64>> {
    let sql = if schema::indexed(db)? {
        "SELECT r.id, p.name FROM workflow_run r LEFT JOIN workflow_progress p ON p.id=r.id
         WHERE p.id IS NULL OR p.status!='complete'
         ORDER BY r.id DESC"
    } else {
        "SELECT id, NULL FROM workflow_run ORDER BY id DESC"
    };
    let mut query = db.prepare(sql).map_err(storage)?;
    let mut rows = query.query([]).map_err(storage)?;
    while let Some(row) = rows.next().map_err(storage)? {
        let name: Option<String> = row.get(1).map_err(storage)?;
        if name.is_some_and(|name| !crate::setup::is_setup(&name)) {
            continue;
        }
        let run = read_run(db, Some(row.get(0).map_err(storage)?))?;
        if run.can_create_spec() {
            return Ok(Some(run.id));
        }
    }
    Ok(None)
}
