//! Both installation paths must yield exactly the disposable runtime schema.
use anyhow::Result;
use rusqlite::Connection;
use store::{Schema, Store, local};

fn objects(db: &Connection) -> Result<Vec<String>> {
    let mut stmt = db.prepare(
        "SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    Ok(stmt.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?)
}

#[test]
fn whole_schema_matches_independent_installers_and_a_fresh_checkout() -> Result<()> {
    let whole = Connection::open_in_memory()?;
    let ddl = include_str!("../../../../../schema.sql");
    whole.execute_batch(ddl)?;
    whole.execute_batch(ddl)?;
    store::check_database(&whole)?;
    let db = Connection::open_in_memory()?;
    for section in [Schema::Index, Schema::Workflows, Schema::Logs] {
        db.execute_batch(section.sql()?)?;
    }
    let root = tempfile::tempdir()?;
    store::init(root.path(), None)?;
    let installed = Connection::open(root.path().join(local::LOCAL).join(Store::FILE))?;
    assert_eq!(objects(&db)?, objects(&whole)?);
    assert_eq!(objects(&installed)?, objects(&whole)?);
    let mut tables = installed.prepare(
        "SELECT name FROM pragma_table_list WHERE schema = 'main'
         AND type != 'shadow' AND name NOT GLOB 'sqlite_*' ORDER BY name",
    )?;
    let names =
        tables.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    assert_eq!(
        names,
        [
            "code_declaration",
            "code_file",
            "code_fingerprint",
            "code_mention",
            "code_posting",
            "code_reference",
            "embedding",
            "log",
            "workflow_assignment",
            "workflow_instruction",
            "workflow_output",
            "workflow_run",
            "workflow_stage",
            "workflow_submission",
        ]
    );
    Ok(())
}
