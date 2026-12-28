use anyhow::Result;
use rusqlite::{Connection, params};

use super::{reviewed::ReviewedDoc, seed};
use crate::database_error;

pub(super) fn load(db: &Connection, id: Option<&str>) -> Result<Vec<ReviewedDoc>> {
    if !db.table_exists(None, crate::database::DOCUMENTS).map_err(database_error)? {
        return Ok(Vec::new());
    }
    let mut query = db
        .prepare(
            "SELECT id, template, body, hashes, generation FROM docs_documents
         WHERE ?1 IS NULL OR id = ?1 ORDER BY id",
        )
        .map_err(database_error)?;
    let rows = query.query([id]).map_err(database_error)?;
    let mut docs = collect_documents(rows)?;
    if !docs.is_empty() && seed::seeded(db)? {
        let templates = seed::list(Some(db))?;
        for doc in &mut docs {
            doc.check_template(templates.iter().find(|t| t.id == doc.template));
        }
    }
    Ok(docs)
}

fn collect_documents(mut rows: rusqlite::Rows<'_>) -> Result<Vec<ReviewedDoc>> {
    let mut docs = Vec::new();
    while let Some(row) = rows.next().map_err(database_error)? {
        docs.push(ReviewedDoc::from_row(row)?);
    }
    Ok(docs)
}

pub(super) fn put(db: &Connection, doc: &ReviewedDoc) -> Result<()> {
    db.execute_batch(crate::Schema::Documents.sql()?).map_err(database_error)?;
    upsert(db, doc)
}

fn upsert(db: &Connection, doc: &ReviewedDoc) -> Result<()> {
    let evidence = serde_json::to_string(&doc.evidence)?;
    db.execute(
        "INSERT INTO docs_documents(id,template,body,hashes,generation) VALUES(?1,?2,?3,?4,?5)
        ON CONFLICT(id) DO UPDATE SET template=excluded.template,body=excluded.body,
        hashes=excluded.hashes,generation=excluded.generation",
        params![doc.id, doc.template, doc.body, evidence, doc.generation],
    )
    .map_err(database_error)?;
    Ok(())
}
