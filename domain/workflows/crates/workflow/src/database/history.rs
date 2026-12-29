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

/// Suggest a review only after completed implementation work. Compute it after
/// freezing the run so a later review can clear the suggestion without a rewrite.
pub(super) fn suggest(db: &Connection, run: &mut Run) -> Result<()> {
    if run.mode != "full"
        || run.current().is_some()
        || run.links.superseded_by.is_some()
        || !run.items.iter().any(crate::Item::implemented)
    {
        return Ok(());
    }
    if schema::initialized(db)? && schema::indexed(db)? {
        run.next_workflow = next_review(db, run.id)?;
    }
    Ok(())
}

// A later review covers earlier changes, even when reading an old run.
// An open scope review also blocks a duplicate across another full interval.
const REVIEW_DUE: &str = "WITH reviews AS (
    SELECT p.id, p.status FROM workflow_progress p JOIN workflow_run r USING (id)
    WHERE p.name=?1 AND p.status!='superseded' AND json_extract(r.content, '$.mode')='full'
)
SELECT EXISTS(SELECT 1 FROM workflow_definition WHERE kind='workflow' AND id=?1)
   AND (?1!='scope' OR NOT EXISTS(SELECT 1 FROM reviews WHERE status!='complete'))
   AND COUNT(*) = ?2
FROM (
    SELECT p.id FROM workflow_progress p JOIN workflow_run r USING (id)
    WHERE p.id > (SELECT coalesce(max(id), 0) FROM reviews) AND p.id<=?3
      AND p.status='complete' AND json_extract(r.content, '$.mode')='full'
      AND EXISTS (
          SELECT 1 FROM json_each(r.content, '$.items') i
          WHERE json_extract(i.value, '$.task.id')=?4 AND json_extract(i.value, '$.status')='done'
      )
    ORDER BY p.id DESC LIMIT ?2
)";

fn next_review(db: &Connection, through: i64) -> Result<Option<String>> {
    let mut query = db.prepare(REVIEW_DUE).map_err(storage)?;
    for (name, interval) in [(crate::design::SCOPE, 10), (crate::design::PACKAGES, 5)] {
        let args = params![name, interval, through, crate::design::IMPLEMENTATION];
        if query.query_row(args, |row| row.get(0)).map_err(storage)? {
            return Ok(Some(name.into()));
        }
    }
    Ok(None)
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
    // Restore labels absent from older snapshots using only frozen instructions.
    for item in &mut run.items {
        item.operation = crate::instruction::operation(&run.name, &item.task.id).map(str::to_owned);
    }
    Ok(run)
}

// The immediate transaction holds the writer lock while both names are reserved.
fn reserve(db: &Transaction<'_>) -> Result<(i64, String)> {
    let latest = db
        .query_row("SELECT coalesce(max(id), 0) FROM workflow_run", [], |row| row.get(0))
        .map_err(storage)?;
    let (id, path) = store::docs::next_workflow_document(db, latest)?;
    db.execute("INSERT INTO workflow_run(id,content) VALUES(?1,'')", [id]).map_err(storage)?;
    Ok((id, path))
}

/// Reserve a run ID and link its evidence and predecessor atomically.
pub(super) fn insert(db: &Transaction<'_>, run: &mut Run, prior: Option<Run>) -> Result<()> {
    let (id, path) = reserve(db)?;
    run.id = id;
    run.links.document_id = Some(path);
    if let Some(mut earlier) = prior {
        run.links.previous_run = Some(earlier.id);
        if earlier.current().is_some() {
            earlier.links.superseded_by = Some(run.id);
            store(db, &earlier)?;
        }
    }
    store(db, run)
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
    if run.links.document_id.is_some() {
        store::docs::record_workflow(db, run.id, &crate::document::Document(run).to_string())?;
    }
    record(db, run)
}

fn record(tx: &Transaction<'_>, run: &Run) -> Result<()> {
    let status = if run.links.superseded_by.is_some() {
        "superseded"
    } else {
        run.current().map_or("complete", |item| item.status.as_str())
    };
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

// A missing progress row must fall back to the snapshot, even on a read-only database.
const PENDING: &str = "SELECT r.id FROM workflow_run r LEFT JOIN workflow_progress p ON p.id=r.id
     WHERE (p.id IS NULL OR (p.status NOT IN ('complete','superseded') AND p.name IN (SELECT value FROM json_each(?1))))
       AND json_valid(r.content) AND json_extract(r.content,'$.name') IN (SELECT value FROM json_each(?1))
     ORDER BY r.id DESC";
const ALL: &str = "SELECT id FROM workflow_run WHERE json_valid(content)
    AND json_extract(content,'$.name') IN (SELECT value FROM json_each(?1)) ORDER BY id DESC";

/// Live, writable checklists in reverse order. Never rebuild summaries from a diagnostic.
pub(super) fn active(db: &Connection, names: &[&str]) -> Result<Vec<Run>> {
    let sql = if schema::indexed(db)? { PENDING } else { ALL };
    let mut query = db.prepare(sql).map_err(storage)?;
    let names = serde_json::to_string(names)?;
    let ids = query.query_map([names], |row| row.get(0)).map_err(storage)?;
    let mut runs = Vec::new();
    for id in ids {
        let run = read_run(db, Some(id.map_err(storage)?))?;
        if run.mode == "full" && run.current().is_some() {
            runs.push(run);
        }
    }
    Ok(runs)
}

pub(super) fn pending_setup(db: &Connection) -> Result<Option<i64>> {
    let active = active(db, &crate::setup::NAMES)?;
    Ok(active.iter().find(|run| run.can_create_spec()).map(|run| run.id))
}
