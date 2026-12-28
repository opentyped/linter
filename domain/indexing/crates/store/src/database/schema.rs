//! The tables, as `schema.sql` makes them, and how a file made in another form is made in this one.

use anyhow::Result;
use hash::Sha256;
use rusqlite::Connection;
use sea_query::{Alias, Query, SqliteQueryBuilder, Table};

use super::run;
use crate::Schema;

/// Current index tables, including the FTS table whose shadow tables `SQLite` manages.
const INDEX: [&str; 6] =
    ["file", super::ownership::DECLARATION, "reference", "mention", "fingerprint", "posting"];

/// Keep cached embeddings. Project annotations have no dependency on index rows.
const SURVIVORS: [&str; 1] = ["embedding"];

/// Where `SQLite` keeps which form a file is in.
const VERSION: &str = "user_version";

/// Editing other sections must never invalidate the code index.
fn version() -> Result<i32> {
    let [a, b, c, d, ..] = <[u8; 32]>::from(Sha256::of(Schema::Index.sql()?.as_bytes()));
    Ok(i32::from_be_bytes([a, b, c, d]))
}

/// Whether the tables are as `schema.sql` makes them.
pub(crate) fn is_current(on: &Connection) -> Result<bool> {
    Ok(on.pragma_query_value(None, VERSION, |row| row.get::<_, i32>(0))? == version()?)
}

/// Only the tables the index owns in the shared file.
fn tables(on: &Connection) -> Result<Vec<String>> {
    let mut query = on.prepare("select name, sql from main.sqlite_schema where type = 'table'")?;
    let mut rows = query.query([])?;
    let mut owned = Vec::new();
    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        if INDEX.contains(&name.as_str())
            || SURVIVORS.contains(&name.as_str())
            || (retired(&row.get::<_, String>(1)?)
                && (name != "note" || !on.prepare("SELECT 1 FROM note LIMIT 1")?.exists([])?))
        {
            owned.push(name);
        }
    }
    Ok(owned)
}

/// Where `table` is copied while the tables are made anew.
fn copy_of(table: &str) -> String {
    format!("{table}_before")
}

/// Has the tables made as `schema.sql` makes them. What lasts comes along, as far as there is still a column
/// for it.
pub(crate) fn remake(on: &Connection) -> Result<()> {
    let tables = tables(on)?;
    let survivors: Vec<&String> =
        tables.iter().filter(|it| SURVIVORS.contains(&it.as_str())).collect();
    for table in &survivors {
        on.execute(&format!("create temp table {} as select * from {table}", copy_of(table)), [])?;
    }
    for table in &tables {
        on.execute(&Table::drop().table(Alias::new(table)).build(SqliteQueryBuilder), [])?;
    }
    on.execute_batch(Schema::Index.sql()?)?;
    for table in survivors {
        bring_back(on, table)?;
    }
    Ok(on.pragma_update(None, VERSION, version()?)?)
}

/// Has what was copied of `table` in it again, as far as there is still a column for it.
fn bring_back(on: &Connection, table: &str) -> Result<()> {
    let is = columns(on, table)?;
    let mut both = columns(on, &copy_of(table))?;
    both.retain(|column| is.contains(column));
    let mut from = Query::select();
    from.columns(both.iter().map(Alias::new)).from(Alias::new(copy_of(table)));
    let mut back = Query::insert();
    back.into_table(Alias::new(table)).columns(both.iter().map(Alias::new)).select_from(from)?;
    run(on, &back)?;
    Ok(on
        .execute(&Table::drop().table(Alias::new(copy_of(table))).build(SqliteQueryBuilder), [])
        .map(drop)?)
}

/// What the columns of `table` are called: none when it is not there.
fn columns(on: &Connection, table: &str) -> Result<Vec<String>> {
    let mut query = on.prepare("select name from pragma_table_info(?1)")?;
    Ok(query.query_map([table], |row| row.get(0))?.collect::<Result<_, _>>()?)
}

/// Compare the original DDL, since unrelated tables may reuse a retired name.
fn retired(sql: &str) -> bool {
    include_str!("../retired.sql").split_terminator(';').any(|old| old.trim() == sql)
}
