//! An assignment owns one checkout at a time. Readers have no private checkpoint.
use crate::Assignment;
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, params};

const WRITERS: i64 = 3;

/// Persist a claim and count only the group snapshots already integrated.
pub(crate) struct Progress<'a> {
    db: &'a Connection,
    pub(crate) item: &'a Assignment,
    pub(crate) integrated: usize,
}

impl<'a> Progress<'a> {
    pub(crate) fn new(db: &'a Connection, item: &'a Assignment) -> Self {
        Self { db, item, integrated: item.checkpoint.integrated }
    }

    pub(crate) fn claim(
        &self,
        agent: &str,
        select: Option<&str>,
        checkpoint: Option<&str>,
    ) -> Result<()> {
        self.db.execute(
            "UPDATE workflow_assignment SET status='active',agent=?1,selected=?2,snapshot=?3 WHERE id=?4",
            params![agent, select, checkpoint, self.item.id],
        )?;
        Ok(())
    }

    pub(crate) fn resume(&self) -> Result<()> {
        self.db.execute(
            "UPDATE workflow_assignment SET status='active' WHERE id=?1",
            [&self.item.id],
        )?;
        Ok(())
    }

    pub(crate) fn conflict(&self) -> Result<()> {
        self.db.execute(
            "UPDATE workflow_assignment SET status='conflict' WHERE id=?1",
            [&self.item.id],
        )?;
        Ok(())
    }

    /// An unchanged group advances the count without replacing the snapshot.
    pub(crate) fn advance(&mut self, head: Option<&str>) -> Result<()> {
        let next = self.integrated + 1;
        self.db.execute(
            "UPDATE workflow_assignment SET status='active',snapshot=COALESCE(?1,snapshot),integrated=?2 WHERE id=?3",
            params![head, i64::try_from(next)?, self.item.id],
        )?;
        self.integrated = next;
        Ok(())
    }
}

pub(crate) fn require_writer_slot(db: &Connection) -> Result<()> {
    let count: i64 = db.query_row(
        "SELECT count(*) FROM workflow_assignment
            WHERE status IN ('active','blocked','conflict') AND snapshot IS NOT NULL",
        [],
        |row| row.get(0),
    )?;
    ensure!(
        count < WRITERS,
        Error::resource_exhausted(
            "three writable checkouts are active. Finish one before claiming more"
        )
    );
    Ok(())
}
