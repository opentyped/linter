//! An assignment owns one checkout at a time. Readers have no private checkpoint.
use crate::{Assignment, StageState, run::Frozen};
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

/// A status read recommends work. Only a claim under the project lock allocates it.
pub(crate) struct WriterSlots(i64);

impl WriterSlots {
    pub(crate) fn available(db: &Connection) -> Result<Self> {
        let used: i64 = db.query_row(
            "SELECT count(*) FROM workflow_assignment
                WHERE status IN ('active','blocked','conflict') AND snapshot IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        Ok(Self(WRITERS - used))
    }

    pub(crate) fn require(self) -> Result<()> {
        ensure!(
            self.0 > 0,
            Error::resource_exhausted(
                "three writable checkouts are active. Finish one before claiming more"
            )
        );
        Ok(())
    }

    pub(super) fn schedule(mut self, stage: &mut StageState, frozen: &Frozen) -> Result<()> {
        for i in 0..stage.assignments.len() {
            let item = &stage.assignments[i];
            if item.status == "ready" && item.needs_private_checkout(stage, frozen)? {
                self.0 -= 1;
                if self.0 < 0 {
                    "waiting".clone_into(&mut stage.assignments[i].status);
                }
            }
        }
        Ok(())
    }
}
