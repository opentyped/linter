//! Run status changes commit together with all affected assignments.
use super::{create_stage, now};
use crate::run::{Frozen, SUPERSEDED};
use anyhow::{Context as _, Result};
use rusqlite::{Connection, params};

pub(crate) fn begin(
    db: &Connection,
    id: i64,
    request: &str,
    definition: &Frozen,
    base: &str,
) -> Result<()> {
    let flow = definition.flow()?;
    let tx = db.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO workflow_run(id,workflow,request,definition,baseline,status,started_at)
             VALUES (?1,?2,?3,?4,?5,'active',?6)",
        params![id.to_string(), flow.id, request, serde_json::to_string(definition)?, base, now()?],
    )?;
    if let Some(previous) = definition.previous_run {
        close(&tx, previous, SUPERSEDED)?;
    }
    create_stage(&tx, id, 1, base, flow.stages.first().context("missing initial stage")?)?;
    Ok(tx.commit()?)
}

pub(crate) fn cancel_run(db: &Connection, id: i64) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    close(&tx, id, "cancelled")?;
    Ok(tx.commit()?)
}

pub(crate) fn applied(db: &Connection, id: i64) -> Result<()> {
    db.execute(
        "UPDATE workflow_run SET status='applied',ended_at=?1 WHERE id=?2 AND status='review'",
        params![now()?, id.to_string()],
    )?;
    Ok(())
}

fn close(db: &Connection, id: i64, status: &str) -> Result<()> {
    db.execute(
        "UPDATE workflow_assignment SET status='cancelled' WHERE status!='complete' AND stage_id IN
            (SELECT id FROM workflow_stage WHERE run_id=?1)",
        [id.to_string()],
    )?;
    db.execute(
        "UPDATE workflow_stage SET status='cancelled' WHERE run_id=?1 AND status='active'",
        [id.to_string()],
    )?;
    db.execute("UPDATE workflow_run SET status=?3,ended_at=?1 WHERE id=?2 AND status IN ('active','review')",params![now()?,id.to_string(),status])?;

    Ok(())
}
