//! Recognize project storage before changing journal mode or installing any tables.

use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, ErrorCode};

use super::failure::database_error;

pub(crate) const DECLARATION: &str = "declaration";

pub(crate) const ANNOTATION: &str = "annotation";
pub(crate) const START_LINE: &str = "start_line";
/// Field linking a document or annotation to a project workflow run.
pub const WORKFLOW_ID: &str = "workflow_id";

pub(crate) const DOCUMENTS: &str = "docs_documents";

pub(crate) const TEMPLATES: &str = "docs_templates";

/// Catalog table shared by project detection and workflow initialization.
pub const WORKFLOW_DEFINITION: &str = "workflow_definition";

/// Accept an empty database or a schema belonging to a current or older project.
/// A project can start with just a lock, documents, workflows or a code index.
///
/// # Errors
/// Reject an unreadable or unrelated database without disclosing its contents.
pub fn check_database(db: &Connection) -> Result<()> {
    let recognized = project(db).map_err(schema_error)?;
    ensure!(
        recognized,
        Error::failed_precondition(
            "Unrecognized project database. Check the selected directory or restore the project database.",
        )
    );
    Ok(())
}

fn schema_error(cause: rusqlite::Error) -> anyhow::Error {
    match cause.sqlite_error_code() {
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => {
            anyhow::Error::new(cause).context(Error::failed_precondition(
                "Cannot read the project database. Check the selected directory or restore a backup.",
            ))
        }
        _ => database_error(cause),
    }
}

fn project(db: &Connection) -> rusqlite::Result<bool> {
    let mut query = db.prepare("SELECT type, name FROM main.sqlite_schema")?;
    let mut rows = query.query([])?;
    let mut empty = true;
    while let Some(row) = rows.next()? {
        empty = false;
        if row.get::<_, String>(0)? == "table" && recognized(db, &row.get::<_, String>(1)?)? {
            return Ok(true);
        }
    }
    Ok(empty)
}

const LOG_COLUMNS: &[&str] =
    &["timestamp_ms", "duration_ms", "origin", "operation", WORKFLOW_ID, "position", "error_kind"];

/// Check stable columns, allowing additions and unrelated tables. Older indexes used
/// `symbol` before `declaration`; a legacy note table may still carry user data.
fn recognized(db: &Connection, table: &str) -> rusqlite::Result<bool> {
    let (key, fields): (&[&str], &[&str]) = match table {
        "architecture_state" => (&["path"], &["content"]),
        "activity_log" => (&["id"], LOG_COLUMNS),
        WORKFLOW_DEFINITION => (&["kind", "id"], &["content"]),
        "workflow_run" | TEMPLATES => (&["id"], &["content"]),
        DOCUMENTS => (&["id"], &["template", "body", "hashes", "generation"]),
        ANNOTATION => (
            &["id"],
            &[
                "subject",
                "path",
                START_LINE,
                "end_line",
                "digest",
                "note",
                "generation",
                WORKFLOW_ID,
            ],
        ),
        "note" => (&["id"], &["path", "symbol", "author", "text"]),
        DECLARATION | "symbol" => (&["id"], &["file", "parent", "kind", "name", "first", "last"]),
        _ => return Ok(false),
    };
    // Match the primary key too. Incidental column names are insufficient.
    let sql = "SELECT name, pk FROM pragma_table_info(?1, 'main') ORDER BY pk";
    let mut query = db.prepare(sql)?;
    let mut rows = query.query([table])?;
    let mut columns = Vec::new();
    let mut primary = Vec::new();
    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        if row.get::<_, i32>(1)? > 0 {
            primary.push(name);
        } else {
            columns.push(name);
        }
    }
    Ok(primary == key && fields.iter().all(|name| columns.iter().any(|column| column == name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreign_database_cannot_claim_a_project_table_by_name() -> Result<()> {
        let db = Connection::open_in_memory()?;
        check_database(&db)?;
        db.execute_batch("CREATE TABLE workflow_run(id INTEGER, content TEXT)")?;
        check_database(&db).unwrap_err();
        db.execute_batch(
            "CREATE VIEW architecture_state AS SELECT id AS path, content FROM workflow_run",
        )?;
        check_database(&db).unwrap_err();
        Ok(())
    }

    #[test]
    fn foreign_database_cannot_receive_templates() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE unrelated(value TEXT)")?;
        let tx = db.transaction()?;
        let failure = Error::from(crate::docs::seed_in(&tx).unwrap_err());
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
        assert!(!tx.table_exists(None, TEMPLATES)?);
        Ok(())
    }

    #[test]
    fn foreign_database_check_recognizes_older_stores() -> Result<()> {
        for schema in [
            "CREATE TABLE workflow_run(id INTEGER PRIMARY KEY, content TEXT NOT NULL) STRICT",
            "CREATE TABLE architecture_state(path TEXT PRIMARY KEY NOT NULL, content TEXT NOT NULL) STRICT",
            "CREATE TABLE note(id INTEGER PRIMARY KEY, path TEXT, symbol TEXT, author TEXT, text TEXT, at INTEGER)",
        ] {
            let db = Connection::open_in_memory()?;
            db.execute_batch(schema)?;
            db.execute_batch("PRAGMA query_only=ON")?;
            check_database(&db)?;
        }
        Ok(())
    }
}
