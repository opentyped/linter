//! Install portable defaults without importing any project's documents.
use super::template::{Template, defaults};
use anyhow::Result;
use rusqlite::{Connection, Transaction, params};

/// Install missing document templates in the caller's transaction.
///
/// # Errors
/// If storage or serialization fails.
pub fn seed_in(tx: &Transaction<'_>) -> Result<Vec<String>> {
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS docs_templates(
        id TEXT PRIMARY KEY, content TEXT NOT NULL
        CHECK (json_valid(content) AND json_extract(content, '$.id') IS id)
    ) STRICT;",
    )?;
    let mut added = Vec::new();
    let mut stmt = tx.prepare(
        "INSERT INTO docs_templates(id,content) VALUES(?1,?2) ON CONFLICT(id) DO NOTHING",
    )?;
    for template in defaults() {
        if stmt.execute(params![template.id, serde_json::to_string(&template)?])? > 0 {
            added.push(template.id);
        }
    }
    Ok(added)
}

pub(super) fn list(db: Option<&Connection>) -> Result<Vec<Template>> {
    if let Some(db) = db
        && seeded(db)?
    {
        let mut query = db.prepare("SELECT content FROM docs_templates ORDER BY rowid")?;
        let rows = query.query_map([], |row| row.get::<_, String>(0))?;
        return rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect();
    }
    Ok(Vec::from(defaults()))
}

/// Whether this database already has a project template catalog.
///
/// # Errors
/// If the database schema cannot be read.
pub fn seeded(db: &Connection) -> Result<bool> {
    Ok(db.table_exists(None, "docs_templates")?)
}
