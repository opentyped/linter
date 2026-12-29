use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, ToSql, Transaction, params};

use super::{evidence::Evidence, reviewed::ReviewedDoc};
use crate::{
    Schema,
    database::{DOCUMENTS, WORKFLOW_ID, require_run},
    database_error,
};

fn linked(db: &Connection) -> Result<bool> {
    db.prepare("SELECT 1 FROM pragma_table_info(?1, 'main') WHERE name = ?2")
        .map_err(database_error)?
        .exists([DOCUMENTS, WORKFLOW_ID])
        .map_err(database_error)
}

pub(super) fn install(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(Schema::Runs.sql()?).map_err(database_error)?;
    // The index in the documents section requires the column on older tables too.
    if tx.table_exists(None, DOCUMENTS).map_err(database_error)? && !linked(tx)? {
        tx.execute_batch(
            "ALTER TABLE docs_documents ADD COLUMN workflow_id INTEGER
             REFERENCES workflow_run(id) ON DELETE SET NULL",
        )
        .map_err(database_error)?;
    }
    tx.execute_batch(Schema::Documents.sql()?).map_err(database_error)
}

#[derive(Clone, Copy)]
pub(super) enum Selection<'a> {
    Read(&'a str),
    Edit(&'a str),
    List(Option<i64>),
    Search(Option<i64>),
    Stale,
}

// Only a run preview marks a managed document. A template name or link alone is not enough.
const MANAGED: &str = "template = 'workflow' AND json_type(hashes, '$.workflow') IS 'object'";

impl Selection<'_> {
    fn filter(self, link: &str) -> String {
        match self {
            Self::Read(_) | Self::Edit(_) => "WHERE id = ?1".into(),
            Self::Search(Some(_)) | Self::List(Some(_)) => format!("WHERE {link} = ?1"),
            Self::Search(None) | Self::List(None) => String::new(),
            Self::Stale => format!("WHERE NOT ({MANAGED})"),
        }
    }

    fn sql(self, db: &Connection) -> Result<String> {
        let link = if linked(db)? { WORKFLOW_ID } else { "NULL" };
        let filter = self.filter(link);
        let body = match self {
            Self::Read(_) | Self::Stale | Self::Search(_) => "body".into(),
            _ => format!("CASE WHEN {MANAGED} THEN '' ELSE body END"),
        };
        Ok(format!(
            "SELECT id, template, {body}, hashes, generation, {link}
             FROM docs_documents {filter} ORDER BY id"
        ))
    }

    pub(super) fn load(self, db: &Connection) -> Result<Vec<ReviewedDoc>> {
        if !db.table_exists(None, DOCUMENTS).map_err(database_error)? {
            return Ok(Vec::new());
        }
        let mut query = db.prepare(&self.sql(db)?).map_err(database_error)?;
        let args: &[&dyn ToSql] = match &self {
            Self::Read(id) | Self::Edit(id) => &[id],
            Self::Search(Some(run)) | Self::List(Some(run)) => &[run],
            _ => &[],
        };
        let rows = query.query_and_then(args, ReviewedDoc::from_row).map_err(database_error)?;
        rows.collect::<Result<_>>().map_err(database_error)
    }
}

pub(super) fn editable(db: &Connection, id: &str) -> Result<Option<ReviewedDoc>> {
    let previous = Selection::Edit(id).load(db)?.pop();
    ensure!(
        previous.as_ref().is_none_or(|doc| doc.evidence.workflow.is_none()),
        Error::failed_precondition(format!("document {id} is managed by the workflow runner"))
            .with("id", id)
    );
    Ok(previous)
}

pub(super) fn valid_run(id: i64) -> Result<()> {
    ensure!(id > 0, Error::invalid_argument("expected a positive workflow run id").at(WORKFLOW_ID));
    Ok(())
}

fn validate_link(db: &Connection, doc: &ReviewedDoc) -> Result<()> {
    if let Some(id) = doc.workflow_id {
        ensure!(
            doc.header.template != "workflow",
            Error::invalid_argument("only the runner can link a workflow template to a run")
                .at(WORKFLOW_ID)
        );
        valid_run(id)?;
        require_run(db, id)?;
    }
    Ok(())
}

pub(super) fn put(
    db: &Transaction<'_>,
    doc: &ReviewedDoc,
    check: impl FnOnce(&Transaction<'_>, &str, &str) -> Result<()>,
) -> Result<()> {
    validate_link(db, doc)?;
    check(db, &doc.header.id, &doc.body)?;
    let evidence = serde_json::to_string(&doc.evidence)?;
    let header = &doc.header;
    let args =
        params![header.id, header.template, doc.body, evidence, doc.generation, doc.workflow_id];
    db.execute(
        "INSERT INTO docs_documents(id,template,body,hashes,generation,workflow_id)
         VALUES(?1,?2,?3,?4,?5,?6)
         ON CONFLICT(id) DO UPDATE SET template=excluded.template,body=excluded.body,
         hashes=excluded.hashes,generation=excluded.generation,workflow_id=excluded.workflow_id",
        args,
    )
    .map_err(database_error)?;
    Ok(())
}

/// Canonical document id for a workflow run.
#[must_use]
pub fn workflow_document(workflow_id: i64) -> String {
    format!("workflows/{workflow_id}")
}

/// First free run document after the latest run. Authored documents can use the same path.
///
/// # Errors
/// If storage fails or all remaining run IDs are occupied.
pub fn next_workflow_document(tx: &Transaction<'_>, mut id: i64) -> Result<(i64, String)> {
    let mut occupied =
        tx.prepare("SELECT 1 FROM docs_documents WHERE id=?1").map_err(database_error)?;
    loop {
        id = id.checked_add(1).ok_or_else(|| Error::failed_precondition("no workflow IDs left"))?;
        let path = workflow_document(id);
        if !occupied.exists([&path]).map_err(database_error)? {
            return Ok((id, path));
        }
    }
}

/// Replace the Markdown for an existing run in the runner's transaction.
///
/// # Errors
/// Invalid or missing run, invalid Markdown, an occupied slug or storage failure.
pub fn record_workflow(tx: &Transaction<'_>, workflow_id: i64, body: &str) -> Result<()> {
    valid_run(workflow_id)?;
    require_run(tx, workflow_id)?;
    let id = workflow_document(workflow_id);
    let evidence = serde_json::to_string(&Evidence::workflow(body)?)?;
    install(tx)?;
    let written = tx
        .execute(&record_sql(), params![id, body, evidence, workflow_id])
        .map_err(database_error)?;
    ensure!(
        written == 1,
        Error::already_exists(format!("document {id} already exists")).with("id", id)
    );
    Ok(())
}

fn record_sql() -> String {
    format!(
        "INSERT INTO docs_documents(id,template,body,hashes,generation,workflow_id)
         VALUES(?1,'workflow',?2,?3,1,?4)
         ON CONFLICT(id) DO UPDATE SET body=excluded.body, hashes=excluded.hashes,
         generation=generation+1 WHERE workflow_id=excluded.workflow_id AND {MANAGED}"
    )
}
