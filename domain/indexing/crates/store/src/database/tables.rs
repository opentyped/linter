//! Prove which tables a writer may change inside the current write transaction.

use std::{collections::BTreeMap, sync::OnceLock};

use anyhow::{Result, ensure};
use error::Error;
use rusqlite::Connection;

use super::legacy;
use crate::Schema;

const EMBEDDING: &str = "embedding";

type Definitions = BTreeMap<String, String>;

/// Let `SQLite` normalize the root schema exactly as it normalizes a project database.
/// Virtual tables own their shadow tables. `SQLite` manages those with their parent.
fn expected(
    section: Schema,
    cache: &'static OnceLock<Definitions>,
) -> Result<&'static Definitions> {
    if let Some(tables) = cache.get() {
        return Ok(tables);
    }
    let empty = Connection::open_in_memory()?;
    empty.execute_batch(section.sql()?)?;
    let definitions = definitions(&empty)?;
    Ok(cache.get_or_init(|| definitions))
}

static INDEX: OnceLock<Definitions> = OnceLock::new();

fn definitions(db: &Connection) -> Result<Definitions> {
    let mut statement = db.prepare(
        "SELECT name, sql FROM main.sqlite_schema
         WHERE type IN ('table', 'view') AND name NOT GLOB 'sqlite_*' AND name IN (
            SELECT name FROM pragma_table_list WHERE schema = 'main' AND type IN ('table', 'virtual', 'view')
         )",
    )?;
    Ok(statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<Result<_, _>>()?)
}

fn conflict() -> Error {
    Error::failed_precondition(
        "Cannot replace the code index without changing unrelated data. Check the project database.",
    )
}

/// Log writes and retention may fire triggers or cascade into a project extension.
pub(crate) fn check_logs(db: &Connection) -> Result<()> {
    static LOGS: OnceLock<Definitions> = OnceLock::new();
    let expected = expected(Schema::Logs, &LOGS)?;
    let actual = definitions(db)?;
    ensure!(
        expected.iter().all(|(name, sql)| actual.get(name) == Some(sql))
            && independent(db, |name| expected.contains_key(name))?,
        Error::failed_precondition(
            "Cannot update the activity log without affecting unrelated data."
        )
    );
    Ok(())
}

/// A matching version does not prove that the entire index is still present.
pub(super) fn has_index(db: &Connection) -> Result<bool> {
    let expected = expected(Schema::Index, &INDEX)?;
    let actual = definitions(db)?;
    Ok(expected.iter().all(|(name, sql)| {
        actual
            .get(name)
            .is_some_and(|found| found == sql || (name == EMBEDDING && legacy::owns(name, found)))
    }))
}

/// A second connection can change ownership between opening the project and refreshing it.
pub(super) fn check_refresh(db: &Connection) -> Result<()> {
    let expected = expected(Schema::Index, &INDEX)?;
    ensure!(has_index(db)? && independent(db, |name| expected.contains_key(name))?, conflict());
    Ok(())
}

/// Rebuilds can start with an empty database or with old index tables.
pub(super) fn rebuild(db: &Connection) -> Result<Vec<String>> {
    let expected = expected(Schema::Index, &INDEX)?;
    let mut owned = Vec::new();
    for (name, sql) in definitions(db)? {
        let known = expected.get(&name) == Some(&sql) || legacy::owns(&name, &sql);
        if known {
            if name != "note" || !db.prepare("SELECT 1 FROM note LIMIT 1")?.exists([])? {
                owned.push(name);
            }
        } else {
            ensure!(!expected.contains_key(&name.to_ascii_lowercase()), conflict());
        }
    }
    ensure!(independent(db, |name| owned.iter().any(|entry| entry == name))?, conflict());
    // Current and historical embedding definitions use the same columns and constraints.
    owned.retain(|name| name != EMBEDDING);
    Ok(owned)
}

/// A foreign key can cascade a delete or silently follow a recycled row ID.
/// Include FTS shadow tables in this check. Only `SQLite` may drop them.
fn independent(db: &Connection, owned: impl Fn(&str) -> bool) -> Result<bool> {
    let mut query = db.prepare(
        "SELECT lower(s.name), lower(f.\"table\")
         FROM main.sqlite_schema AS s, pragma_foreign_key_list(s.name, 'main') AS f
         WHERE s.type = 'table'
         UNION ALL SELECT '', lower(tbl_name) FROM main.sqlite_schema WHERE type = 'trigger'",
    )?;
    let mut rows = query.query([])?;
    let mut shadows =
        db.prepare("SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'shadow'")?;
    let names = shadows.query_map([], |row| row.get::<_, String>(0))?;
    let shadows = names.collect::<rusqlite::Result<Vec<_>>>()?;
    let affected = |name: &String| {
        owned(name)
            || (shadows.contains(name)
                && name.rsplit_once('_').is_some_and(|(base, _)| owned(base)))
    };
    while let Some(row) = rows.next()? {
        if affected(&row.get(1)?) && !affected(&row.get(0)?) {
            return Ok(false);
        }
    }
    Ok(true)
}
