//! Prove which tables a writer may change inside the current write transaction.

use std::{collections::BTreeMap, sync::OnceLock};

use anyhow::{Result, ensure};
use error::Error;
use rusqlite::Connection;

use crate::Schema;

/// Table and view names with the SQL that created them.
struct Definitions {
    tables: BTreeMap<String, String>,
}

impl Definitions {
    fn read(db: &Connection) -> Result<Self> {
        let sql = "SELECT name, sql FROM main.sqlite_schema
         WHERE type IN ('table', 'view') AND name NOT GLOB 'sqlite_*' AND name IN (
            SELECT name FROM pragma_table_list WHERE schema = 'main' AND type IN ('table', 'virtual', 'view')
         )";
        let mut statement = db.prepare(sql)?;
        let tables = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        Ok(Self { tables })
    }

    /// An extension can add tables. Every required definition must still match.
    fn covers(&self, expected: &Self) -> bool {
        expected.tables.iter().all(|(name, sql)| self.tables.get(name) == Some(sql))
    }

    /// An incomplete index can be rebuilt. A different table using a reserved name cannot.
    fn rebuild_targets(self, expected: &Self) -> Result<Vec<String>> {
        let mut owned = Vec::new();
        for (name, sql) in self.tables {
            if expected.tables.get(&name) == Some(&sql) {
                owned.push(name);
            } else {
                ensure!(!expected.tables.contains_key(&name.to_ascii_lowercase()), conflict());
            }
        }
        Ok(owned)
    }
}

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
    let definitions = Definitions::read(&empty)?;
    Ok(cache.get_or_init(|| definitions))
}

fn index() -> Result<&'static Definitions> {
    static INDEX: OnceLock<Definitions> = OnceLock::new();
    expected(Schema::Index, &INDEX)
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
    ensure!(
        writable(db, expected)?,
        Error::failed_precondition(
            "Cannot update the activity log without affecting unrelated data."
        )
    );
    Ok(())
}

/// A matching version does not prove that the entire index is still present.
pub(super) fn has_index(db: &Connection) -> Result<bool> {
    let expected = index()?;
    Ok(Definitions::read(db)?.covers(expected))
}

/// A second connection can change ownership between opening the project and refreshing it.
pub(super) fn check_refresh(db: &Connection) -> Result<()> {
    let expected = index()?;
    ensure!(writable(db, expected)?, conflict());
    Ok(())
}

/// Rebuilds can start with an empty database or with old index tables.
pub(super) fn rebuild(db: &Connection) -> Result<Vec<String>> {
    let expected = index()?;
    let owned = Definitions::read(db)?.rebuild_targets(expected)?;
    ensure!(independent(db, |name| owned.iter().any(|entry| entry == name))?, conflict());
    Ok(owned)
}

fn writable(db: &Connection, expected: &Definitions) -> Result<bool> {
    Ok(Definitions::read(db)?.covers(expected)
        && independent(db, |name| expected.tables.contains_key(name))?)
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
