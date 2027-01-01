//! Publication is serial. A verdict, its output references and the next step commit together.
use crate::{
    Artifact, Assignment, Run, StageState,
    database::{create_stage, now},
    run::{Evidence, Frozen},
};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, params};
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(crate) struct Advance {
    pub skip_approval: bool,
    pub review: bool,
}

/// One task occurrence and its transition in the same transaction.
pub(crate) struct Entry<'a> {
    pub run_id: i64,
    pub stage: &'a StageState,
    pub item: &'a Assignment,
    pub frozen: &'a Frozen,
    pub complete: bool,
}

impl<'a> Entry<'a> {
    pub(crate) fn pending(run: &'a Run, frozen: &'a Frozen, claimed: &Assignment) -> Result<Self> {
        let stage = run.current()?;
        let item = stage.assignment(&claimed.id)?;
        let position = item.pending()?.position;
        ensure!(
            position == claimed.pending()?.position && item.status == claimed.status,
            Error::aborted("the assignment changed during verification")
        );
        Ok(Self {
            run_id: run.header.id,
            stage,
            item,
            frozen,
            complete: item.tasks.len() == position,
        })
    }

    fn insert(
        &self,
        db: &Connection,
        verdict: &str,
        verification: &Value,
        outputs: &[Artifact],
    ) -> Result<()> {
        db.execute(
            "INSERT INTO workflow_submission(assignment_id,position,at,verdict,verification)
            VALUES (?1,?2,?3,?4,?5)",
            params![
                self.item.id,
                i64::try_from(self.item.pending()?.position)?,
                now()?,
                verdict,
                verification.to_string()
            ],
        )?;
        let submission = db.last_insert_rowid();
        for output in outputs {
            super::outputs::insert(output, db, submission)?;
        }
        Ok(())
    }

    pub(crate) fn reject(&self, db: &Connection, verdict: &str, message: &str) -> Result<()> {
        let tx = db.unchecked_transaction()?;
        self.insert(&tx, verdict, &json!({"reason":message}), &[])?;
        if verdict == "blocked" {
            tx.execute(
                "UPDATE workflow_assignment SET status='blocked' WHERE id=?1",
                [&self.item.id],
            )?;
        }
        tx.commit()?;
        tracing::warn!(run_id=self.run_id,assignment_id=%self.item.id,verdict,"Submission did not pass");
        Ok(())
    }

    pub(crate) fn accept(
        &self,
        tx: &Connection,
        evidence: &Evidence,
        advance: Option<Advance>,
    ) -> Result<()> {
        self.insert(tx, "passed", &evidence.verification, &evidence.artifacts)?;
        let status = if self.complete { "complete" } else { "active" };
        let snapshot = if evidence.proposal.is_some() || self.complete {
            Some(evidence.snapshot.as_str())
        } else {
            None
        };
        tx.execute("UPDATE workflow_assignment SET status=?1,snapshot=?2,agent=COALESCE(agent,'owner') WHERE id=?3",
            params![status,snapshot,self.item.id])?;
        if let Some(advance) = advance {
            self.advance(tx, &evidence.snapshot, advance)?;
        } else if self.complete {
            tx.execute("UPDATE workflow_assignment SET status='ready' WHERE stage_id=?1 AND role='coordinator'
                AND NOT EXISTS (SELECT 1 FROM workflow_assignment WHERE stage_id=?1 AND role='group' AND status!='complete')",
                [self.stage.id])?;
        }
        Ok(())
    }

    fn advance(&self, db: &Connection, snapshot: &str, advance: Advance) -> Result<()> {
        db.execute(
            "UPDATE workflow_stage SET status='complete',snapshot=?1 WHERE id=?2",
            params![snapshot, self.stage.id],
        )?;
        let next = self.next_stage(db, snapshot, advance.skip_approval)?;
        if next < self.frozen.flow()?.stages.len() {
            create_stage(db, self.run_id, next + 1, snapshot, self.frozen)?;
        } else {
            self.finish(db, advance.review)?;
        }
        Ok(())
    }

    fn next_stage(&self, db: &Connection, snapshot: &str, skip_approval: bool) -> Result<usize> {
        let mut next = self.stage.position;
        let stages = &self.frozen.flow()?.stages;
        if let Some(stage) = stages.get(next).filter(|_| skip_approval) {
            next += 1;
            db.execute(
                "INSERT INTO workflow_stage(run_id,position,name,baseline,snapshot,status)
                 VALUES (?1,?2,?3,?4,?4,'unchanged')",
                params![self.run_id.to_string(), i64::try_from(next)?, stage.name, snapshot],
            )?;
        }
        Ok(next)
    }

    fn finish(&self, db: &Connection, review: bool) -> Result<()> {
        let status = if review { "review" } else { "complete" };
        let ended = if review { None } else { Some(now()?) };
        db.execute(
            "UPDATE workflow_run SET status=?1,ended_at=?2 WHERE id=?3",
            params![status, ended, self.run_id.to_string()],
        )?;
        Ok(())
    }
}
