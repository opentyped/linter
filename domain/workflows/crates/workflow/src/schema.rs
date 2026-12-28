//! Installing storage never seeds or replaces catalog definitions.
use anyhow::Result;
use rusqlite::Connection;
use store::database_error as storage;

pub(super) fn initialized(db: &Connection) -> Result<bool> {
    db.table_exists(None, store::WORKFLOW_DEFINITION).map_err(storage)
}

pub(super) fn indexed(db: &Connection) -> Result<bool> {
    db.table_exists(None, "workflow_progress").map_err(storage)
}

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(store::Schema::Runs.sql()?).map_err(storage)?;
    db.execute_batch(store::Schema::Workflows.sql()?).map_err(storage)
}
