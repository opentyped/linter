//! Catalog writes are atomic across a definition and all its references.
use crate::{Catalog, bootstrap};
use anyhow::{Result, bail, ensure};
use error::Error;
use rusqlite::{Connection, OptionalExtension as _, TransactionBehavior};
use store::database_error as storage;
pub(super) fn edit(
    db: &mut Connection,
    change: impl FnOnce(&Connection) -> Result<()>,
) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
    change(&tx)?;
    // A dangling reference rolls back the entire write.
    read_catalog(&tx)?.validate()?;
    tx.commit().map_err(storage)
}

pub(super) fn save_entry(
    db: &Connection,
    kind: &str,
    id: &str,
    item: &impl serde::Serialize,
) -> Result<()> {
    db.execute(
        "INSERT INTO workflow_definition(kind,id,content) VALUES(?1,?2,?3)
        ON CONFLICT(kind,id) DO UPDATE SET content=excluded.content",
        [kind, id, &serde_json::to_string(item)?],
    )
    .map_err(storage)?;
    Ok(())
}

pub(super) fn delete_entry(db: &Connection, kind: &str, id: &str) -> Result<()> {
    let count = db
        .execute("DELETE FROM workflow_definition WHERE kind=?1 AND id=?2", [kind, id])
        .map_err(storage)?;
    ensure!(count == 1, Error::not_found(format!("no {kind} named {id}")));
    Ok(())
}

pub(super) fn read_catalog(db: &Connection) -> Result<Catalog> {
    let mut catalog = Catalog::default();
    let mut query = db
        .prepare("SELECT kind,content FROM workflow_definition ORDER BY kind,id")
        .map_err(storage)?;
    let mut rows = query.query([]).map_err(storage)?;
    while let Some(row) = rows.next().map_err(storage)? {
        load_entry(&mut catalog, row)?;
    }
    Ok(catalog)
}

fn load_entry(catalog: &mut Catalog, row: &rusqlite::Row<'_>) -> Result<()> {
    let data: String = row.get(1).map_err(storage)?;
    match row.get::<_, String>(0).map_err(storage)?.as_str() {
        "skill" => catalog.skills.push(serde_json::from_str(&data)?),
        "task" => catalog.tasks.push(serde_json::from_str(&data)?),
        "workflow" => catalog.workflows.push(serde_json::from_str(&data)?),
        _ => bail!(Error::internal("invalid stored catalog entry")),
    }
    Ok(())
}

pub(super) fn seed(tx: &Connection, catalog: Catalog) -> Result<()> {
    for s in catalog.skills {
        save_entry(tx, "skill", &s.id, &s)?;
    }
    for t in catalog.tasks {
        save_entry(tx, "task", &t.id, &t)?;
    }
    for workflow in catalog.workflows {
        seed_workflow(tx, &workflow)?;
    }
    Ok(())
}

fn seed_workflow(tx: &Connection, workflow: &crate::Workflow) -> Result<()> {
    let saved: Option<String> = tx
        .query_row(
            "SELECT content FROM workflow_definition WHERE kind='workflow' AND id=?1",
            [&workflow.id],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage)?;
    if let Some(json) = saved
        && !bootstrap::Bootstrap::previous_default(&serde_json::from_str(&json)?)?
    {
        return Ok(());
    }
    save_entry(tx, "workflow", &workflow.id, workflow)
}
