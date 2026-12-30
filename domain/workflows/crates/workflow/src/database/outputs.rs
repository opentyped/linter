//! Only immutable object IDs are stored here. Bodies live in Git or local output files.
use crate::Artifact;
use anyhow::{Context as _, Result};
use error::Error;
use rusqlite::{Connection, OptionalExtension as _, params};
use std::collections::BTreeSet;

pub(crate) fn address(db: &Connection, id: i64) -> Result<(String, String)> {
    db.query_row("SELECT kind,object FROM workflow_output WHERE id=?1", [id], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
    .optional()?
    .context(Error::not_found("unknown workflow output"))
}

pub(crate) fn remove_history(db: &Connection, id: i64) -> Result<Option<BTreeSet<String>>> {
    db.execute("DELETE FROM workflow_run WHERE id=?1", [id.to_string()])?;
    // A live writer may have created an output whose reference hasn't been published.
    if db.query_row("SELECT EXISTS(SELECT 1 FROM workflow_run WHERE status='active')", [], |r| {
        r.get::<_, bool>(0)
    })? {
        return Ok(None);
    }
    let mut query =
        db.prepare("SELECT DISTINCT object FROM workflow_output WHERE kind!='patch'")?;
    Ok(Some(query.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?))
}
pub(crate) fn insert(artifact: &Artifact, db: &Connection, id: i64) -> Result<()> {
    db.execute(
        "INSERT INTO workflow_output(submission_id,name,kind,object,size) VALUES (?1,?2,?3,?4,?5)",
        params![id, artifact.name, artifact.kind, artifact.object, i64::try_from(artifact.size)?],
    )?;
    Ok(())
}
