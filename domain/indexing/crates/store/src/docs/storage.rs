use std::path::Path;

use anyhow::{Result, ensure};
use error::Kind;
use rusqlite::{Connection, OpenFlags, params};

use super::reviewed::ReviewedDoc;
use crate::{Store, database_error};

fn exists(path: &Path) -> Result<bool> {
    path.try_exists().map_err(|error| {
        if error.kind() == std::io::ErrorKind::PermissionDenied {
            anyhow::Error::new(error)
                .context(Kind::PermissionDenied.message("cannot access document database"))
        } else {
            error.into()
        }
    })
}

fn check(directory: &Path) -> Result<()> {
    ensure!(!directory.is_symlink(), Kind::FailedPrecondition.message("symlinked arch directory"));
    for name in crate::local::DATABASE_FILES {
        let file = directory.join(name);
        ensure!(
            !file.is_symlink() && (!exists(&file)? || file.is_file()),
            Kind::FailedPrecondition.message("unsafe database path")
        );
    }
    Ok(())
}

pub(super) fn connect(root: &Path, write: bool) -> Result<Option<Connection>> {
    let directory = root.join("arch");
    let path = directory.join(Store::FILE);
    check(&directory)?;
    if !exists(&path)? {
        return Ok(None);
    }
    let flags =
        if write { OpenFlags::SQLITE_OPEN_READ_WRITE } else { OpenFlags::SQLITE_OPEN_READ_ONLY };
    let db = Connection::open_with_flags(path, flags).map_err(database_error)?;
    db.busy_timeout(std::time::Duration::from_mins(1)).map_err(database_error)?;
    Ok(Some(db))
}

pub(super) fn load(db: &Connection, id: Option<&str>) -> Result<Vec<ReviewedDoc>> {
    if !db.table_exists(None, "docs_documents").map_err(database_error)? {
        return Ok(Vec::new());
    }
    let mut query = db
        .prepare(
            "SELECT id, template, body, hashes, generation FROM docs_documents
         WHERE ?1 IS NULL OR id = ?1 ORDER BY id",
        )
        .map_err(database_error)?;
    let rows = query.query([id]).map_err(database_error)?;
    collect_documents(rows)
}

fn collect_documents(mut rows: rusqlite::Rows<'_>) -> Result<Vec<ReviewedDoc>> {
    let mut docs = Vec::new();
    while let Some(row) = rows.next().map_err(database_error)? {
        docs.push(ReviewedDoc::from_row(row)?);
    }
    Ok(docs)
}

pub(super) fn put(db: &Connection, doc: &ReviewedDoc) -> Result<()> {
    db.execute(
        "CREATE TABLE IF NOT EXISTS docs_documents(
        id TEXT PRIMARY KEY, template TEXT NOT NULL, body TEXT NOT NULL,
        hashes TEXT NOT NULL, generation INTEGER NOT NULL
    ) STRICT",
        [],
    )
    .map_err(database_error)?;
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
