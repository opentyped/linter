//! Read one consistent run snapshot. Bodies and diffs are fetched only on demand.

use super::{assignments::WriterSlots, stages};
use crate::{Run, RunHeader, RunSummary, run::Frozen};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use rusqlite::{Connection, OptionalExtension as _, Row};
use std::path::Path;

const SUMMARIES: &str = "
    SELECT r.id, r.workflow, r.request, r.status, r.started_at, r.ended_at,
           json_extract(r.definition, '$.mode') AS mode,
           (SELECT name FROM workflow_stage
            WHERE run_id = r.id ORDER BY position DESC LIMIT 1) AS stage,
           (SELECT count(*) FROM workflow_stage
            WHERE run_id = r.id AND status IN ('complete', 'unchanged')) AS completed,
           json_array_length(r.definition, '$.catalog.workflows[0].stages') AS total
    FROM workflow_run AS r
    ORDER BY r.started_at DESC, r.rowid DESC";

const RUN: &str = "
    SELECT id, workflow, request, status, started_at, ended_at, definition AS frozen_run, baseline
    FROM workflow_run
    WHERE id = coalesce(?1, (
        SELECT id FROM workflow_run ORDER BY started_at DESC, rowid DESC LIMIT 1
    ))";

const OWNER: &str = "
    SELECT s.run_id
    FROM workflow_assignment AS a
    JOIN workflow_stage AS s ON s.id = a.stage_id
    WHERE a.id = ?1";

pub(super) fn list(db: &Connection) -> Result<Vec<RunSummary>> {
    db.prepare_cached(SUMMARIES)?.query_and_then([], |row| row.summary())?.collect()
}

pub(crate) enum View {
    Stored,
    Schedule,
}

impl View {
    pub(crate) fn load(
        self,
        db: &Connection,
        root: &Path,
        id: Option<i64>,
    ) -> Result<(Run, Frozen)> {
        ensure!(id.is_none_or(|n| n > 0), crate::invalid_run_id("run"));
        let (mut run, frozen) = self.snapshot(db, id)?;
        for stage in &mut run.stages {
            for task in stage.assignments.iter_mut().flat_map(|item| &mut item.tasks) {
                task.describe(&frozen.catalog.tasks);
            }
            stages::checkouts(stage, root, &frozen)?;
        }
        Ok((run, frozen))
    }

    fn snapshot(self, db: &Connection, id: Option<i64>) -> Result<(Run, Frozen)> {
        let tx = db.unchecked_transaction()?;
        let (mut run, frozen) = read(&tx, id)?;
        run.stages = stages::read(&tx, run.header.id, &frozen)?;
        if matches!(self, Self::Schedule)
            && let Some(stage) = run.stages.iter_mut().find(|s| s.status == "active")
        {
            WriterSlots::available(&tx)?.schedule(stage, &frozen)?;
        }
        tx.commit()?;
        Ok((run, frozen))
    }
}

pub(super) fn owner(db: &Connection, assignment: &str) -> Result<i64> {
    let id: String = db
        .prepare_cached(OWNER)?
        .query_row([assignment], |row| row.get(0))
        .optional()?
        .context(Error::not_found("unknown assignment"))?;
    run_id(&id)
}

fn run_id(text: &str) -> Result<i64> {
    let id = text.parse()?;
    ensure!(id > 0, "invalid stored workflow run id");
    Ok(id)
}

fn read(db: &Connection, id: Option<i64>) -> Result<(Run, Frozen)> {
    let mut query = db.prepare_cached(RUN)?;
    let mut rows = query.query([id.map(|n| n.to_string())])?;
    let row = rows.next()?.with_context(|| match id {
        Some(id) => Error::not_found(format!("unknown workflow run {id}")),
        None => Error::not_found("no workflow runs"),
    })?;
    row.detail()
}

trait HistoryRow {
    fn header(&self, mode: String) -> Result<RunHeader>;
    fn summary(&self) -> Result<RunSummary>;
    fn detail(&self) -> Result<(Run, Frozen)>;
}

impl HistoryRow for Row<'_> {
    fn header(&self, mode: String) -> Result<RunHeader> {
        Ok(RunHeader {
            id: run_id(self.get_ref("id")?.as_str()?)?,
            name: self.get("workflow")?,
            request: self.get("request")?,
            mode,
            status: self.get("status")?,
            started_at: self.get("started_at")?,
            ended_at: self.get("ended_at")?,
        })
    }

    fn summary(&self) -> Result<RunSummary> {
        let (completed, total) = stages::counts(self)?;
        Ok(RunSummary {
            header: self.header(self.get("mode")?)?,
            stage: self.get("stage")?,
            completed,
            total,
        })
    }

    fn detail(&self) -> Result<(Run, Frozen)> {
        let frozen: Frozen = serde_json::from_str(self.get_ref("frozen_run")?.as_str()?)?;
        let header = self.header(frozen.mode.clone())?;
        ensure!(header.name == frozen.flow()?.id, "workflow differs from frozen definition");
        let previous_run = frozen.previous_run;
        let baseline = self.get("baseline")?;
        Ok((Run { header, previous_run, baseline, stages: Vec::new() }, frozen))
    }
}
