//! The root schema is executable, and lazy installation must reproduce it.
use anyhow::Result;
use rusqlite::Connection;
use store::Schema;

fn objects(db: &Connection) -> Result<Vec<String>> {
    let mut stmt = db.prepare(
        "SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    Ok(stmt.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?)
}

#[test]
fn whole_schema_matches_independent_installers() -> Result<()> {
    let whole = Connection::open_in_memory()?;
    let ddl = include_str!("../../../../../schema.sql");
    whole.execute_batch(ddl)?;
    whole.execute_batch(ddl)?;
    store::check_database(&whole)?;
    let db = Connection::open_in_memory()?;
    for section in [
        Schema::Index,
        Schema::Architecture,
        Schema::Templates,
        Schema::Documents,
        Schema::Runs,
        Schema::Workflows,
        Schema::Annotations,
        Schema::Logs,
    ] {
        db.execute_batch(section.sql()?)?;
    }
    assert_eq!(objects(&db)?, objects(&whole)?);
    assert!(db.table_exists(None, "activity_log")?);
    assert!(db.table_exists(None, "annotation")?);
    assert!(db.table_exists(None, "posting")?);
    assert!(db.table_exists(None, "workflow_progress")?);
    assert!(db.table_exists(None, "architecture_state")?);
    Ok(())
}

#[test]
fn index_installation_leaves_project_state_alone() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(Schema::Index.sql()?)?;
    for table in [
        "workflow_run",
        "docs_documents",
        "docs_templates",
        "architecture_state",
        "annotation",
        "activity_log",
    ] {
        assert!(!db.table_exists(None, table)?, "{table}");
    }
    Ok(())
}
