use std::path::Path;

use anyhow::{Result, ensure};
use rusqlite::{Connection, OpenFlags, params};

use super::reviewed::ReviewedDoc;
use crate::Store;

fn check(directory: &Path) -> Result<()> {
    ensure!(!directory.is_symlink(), "symlinked arch directory");
    for name in ["arch.db", "arch.db-wal", "arch.db-shm", "arch.db-journal"] {
        let file = directory.join(name);
        ensure!(
            !file.is_symlink() && (!file.try_exists()? || file.is_file()),
            "unsafe database path"
        );
    }
    Ok(())
}

pub(super) fn connect(root: &Path, write: bool) -> Result<Option<Connection>> {
    let directory = root.join("arch");
    let path = directory.join(Store::FILE);
    check(&directory)?;
    let db = if write {
        Store::prepare(&directory)?;
        Connection::open(path)?
    } else if path.try_exists()? {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?
    } else {
        return Ok(None);
    };
    db.busy_timeout(std::time::Duration::from_mins(1))?;
    Ok(Some(db))
}

pub(super) fn load(db: &Connection, id: Option<&str>) -> Result<Vec<ReviewedDoc>> {
    if !db.table_exists(None, "docs_documents")? {
        return Ok(Vec::new());
    }
    let mut query = db.prepare(
        "SELECT id, template, body, hashes, generation FROM docs_documents
         WHERE ?1 IS NULL OR id = ?1 ORDER BY id",
    )?;
    let mut rows = query.query([id])?;
    let mut docs = Vec::new();
    while let Some(row) = rows.next()? {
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
    )?;
    upsert(db, doc)
}

fn upsert(db: &Connection, doc: &ReviewedDoc) -> Result<()> {
    let evidence = serde_json::to_string(&doc.evidence)?;
    db.execute(
        "INSERT INTO docs_documents(id,template,body,hashes,generation) VALUES(?1,?2,?3,?4,?5)
        ON CONFLICT(id) DO UPDATE SET template=excluded.template,body=excluded.body,
        hashes=excluded.hashes,generation=excluded.generation",
        params![doc.id, doc.template, doc.body, evidence, doc.generation],
    )?;
    Ok(())
}
