//! An assignment owns one checkout at a time. Readers have no private checkpoint.
use anyhow::Result;
use rusqlite::{Connection, params};

pub(crate) fn claim(
    db: &Connection,
    assignment: &str,
    agent: &str,
    select: Option<&str>,
    checkpoint: Option<&str>,
) -> Result<()> {
    db.execute("UPDATE workflow_assignment SET status='active',agent=?1,selected=?2,snapshot=?3 WHERE id=?4",
            params![agent,select,checkpoint,assignment])?;
    Ok(())
}

pub(crate) fn resume(db: &Connection, id: &str) -> Result<()> {
    db.execute("UPDATE workflow_assignment SET status='active' WHERE id=?1", [id])?;
    Ok(())
}

pub(crate) fn writers(db: &Connection) -> Result<usize> {
    let count: i64 = db.query_row(
        "SELECT count(*) FROM workflow_assignment
            WHERE status IN ('active','blocked','conflict') AND snapshot IS NOT NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(usize::try_from(count)?)
}

pub(crate) fn conflict(db: &Connection, id: &str) -> Result<()> {
    db.execute("UPDATE workflow_assignment SET status='conflict' WHERE id=?1", [id])?;
    Ok(())
}

pub(crate) fn integrated(
    db: &Connection,
    id: &str,
    head: Option<&str>,
    finished: usize,
) -> Result<()> {
    db.execute("UPDATE workflow_assignment SET status='active',snapshot=COALESCE(?1,snapshot),integrated=?2 WHERE id=?3",
            params![head,i64::try_from(finished)?,id])?;
    Ok(())
}
