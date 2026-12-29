//! Rebuild the code index in place and preserve cached embeddings.

use anyhow::Result;
use hash::Sha256;
use rusqlite::Connection;
use sea_query::{Alias, SqliteQueryBuilder, Table};

use super::tables;
use crate::Schema;

const VERSION: &str = "user_version";

/// Editing other sections must never invalidate the code index.
fn version() -> Result<i32> {
    let [a, b, c, d, ..] = <[u8; 32]>::from(Sha256::of(Schema::Index.sql()?.as_bytes()));
    Ok(i32::from_be_bytes([a, b, c, d]))
}

/// Whether the tables are as `schema.sql` makes them.
pub(crate) fn is_current(on: &Connection) -> Result<bool> {
    Ok(on.pragma_query_value(None, VERSION, |row| row.get::<_, i32>(0))? == version()?
        && tables::has_index(on)?)
}

/// Drop only the disposable tables. The current schema leaves compatible embeddings in place.
pub(crate) fn remake(on: &Connection) -> Result<()> {
    for table in tables::rebuild(on)? {
        on.execute(&Table::drop().table(Alias::new(table)).build(SqliteQueryBuilder), [])?;
    }
    on.execute_batch(Schema::Index.sql()?)?;
    Ok(on.pragma_update(None, VERSION, version()?)?)
}
