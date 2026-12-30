//! Recognize project storage before changing journal mode or installing any tables.

use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, ErrorCode};

use super::failure::database_error;

/// Field linking a document or annotation to a project workflow run.
pub const WORKFLOW_ID: &str = "workflow_id";
/// Run identity table used to recognize execution databases.
pub const RUN_TABLE: &str = "workflow_run";

/// Accept empty databases or a Stopslop index, log or workflow database.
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

fn recognized(db: &Connection, table: &str) -> rusqlite::Result<bool> {
    let (key, fields): (&[&str], &[&str]) = match table {
        "log" => {
            (&["id"], &["at", "level", "target", "message", "fields", "run_id", "assignment_id"])
        }
        RUN_TABLE => (&["id"], &["workflow", "request", "definition", "baseline", "status"]),
        "code_declaration" => (&["id"], &["file", "parent", "kind", "name", "first", "last"]),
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
}
