//! Install portable defaults without importing any project's documents.
use super::template::{Template, defaults};
use crate::database_error;
use anyhow::{Context as _, Result, ensure};
use error::Kind;
use rusqlite::{Connection, Transaction, params};

/// Install missing document templates in the caller's transaction.
///
/// # Errors
/// If storage or serialization fails.
pub fn seed_in(tx: &Transaction<'_>) -> Result<Vec<String>> {
    crate::check_database(tx)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS docs_templates(
        id TEXT PRIMARY KEY, content TEXT NOT NULL
        CHECK (json_valid(content) AND json_extract(content, '$.id') IS id)
    ) STRICT;",
    )
    .map_err(database_error)?;
    install_defaults(tx)
}

fn install_defaults(tx: &Transaction<'_>) -> Result<Vec<String>> {
    let mut added = Vec::new();
    let mut stmt = tx
        .prepare("INSERT INTO docs_templates(id,content) VALUES(?1,?2) ON CONFLICT(id) DO NOTHING")
        .map_err(database_error)?;
    for template in defaults() {
        let content = serde_json::to_string(&template)?;
        if stmt.execute(params![template.id, content]).map_err(database_error)? > 0 {
            added.push(template.id);
        }
    }
    Ok(added)
}

pub(super) fn list(db: Option<&Connection>) -> Result<Vec<Template>> {
    let db =
        db.context(Kind::FailedPrecondition.message("run `linter init` then `linter seed`"))?;
    ensure!(
        seeded(db)?,
        Kind::FailedPrecondition.message("run `linter seed` to install document templates")
    );
    let mut query =
        db.prepare("SELECT content FROM docs_templates ORDER BY rowid").map_err(database_error)?;
    let rows = query.query_map([], |row| row.get::<_, String>(0)).map_err(database_error)?;
    rows.map(|row| Ok(serde_json::from_str(&row.map_err(database_error)?)?)).collect()
}

/// Whether this database already has a project template catalog.
///
/// # Errors
/// If the database schema cannot be read.
pub fn seeded(db: &Connection) -> Result<bool> {
    db.table_exists(None, crate::database::TEMPLATES).map_err(database_error)
}
