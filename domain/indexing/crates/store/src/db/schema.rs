//! The tables, as `schema.sql` makes them, and how a file made in another form is made in this one.

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Query, SqliteQueryBuilder, Table};
use sha2::{Digest as _, Sha256};

use super::run;

/// The tables.
const SQL: &str = include_str!("../schema.sql");

/// The tables of what somebody said, or took time to work out: they outlast a form. What is in the others can
/// be read again.
const LASTING: [&str; 2] = ["meaning", "note"];

/// Where `SQLite` keeps which form a file is in.
const VERSION: &str = "user_version";

/// The form the tables are in: another when `schema.sql` is.
fn version() -> i32 {
    let [a, b, c, d, ..] = <[u8; 32]>::from(Sha256::digest(SQL));
    i32::from_be_bytes([a, b, c, d])
}

/// Whether the tables are as `schema.sql` makes them.
pub(crate) fn is_current(on: &Connection) -> Result<bool> {
    Ok(on.pragma_query_value(None, VERSION, |row| row.get::<_, i32>(0))? == version())
}

/// The tables of the file, as whatever form it is in made them.
fn tables(on: &Connection) -> Result<Vec<String>> {
    // What `SQLite` keeps for itself, and the tables a virtual one keeps its own in, go with it.
    let mut query = on.prepare(
        "select name from pragma_table_list where schema = 'main' and type in ('table', 'virtual') \
        and name not like 'sqlite\\_%' escape '\\'",
    )?;
    Ok(query.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?)
}

/// Where `table` is kept while the tables are made anew.
fn aside(table: &str) -> String {
    format!("{table}_before")
}

/// Has the tables made as `schema.sql` makes them. What lasts comes along, as far as there is still a column
/// for it.
pub(crate) fn remake(on: &Connection) -> Result<()> {
    // A table may go before those that refer to it: they go too, before this is done.
    on.pragma_update(None, "defer_foreign_keys", true)?;
    let tables = tables(on)?;
    let lasting: Vec<&String> = tables.iter().filter(|it| LASTING.contains(&it.as_str())).collect();
    for table in &lasting {
        on.execute(&format!("create temp table {} as select * from {table}", aside(table)), [])?;
    }
    for table in &tables {
        on.execute(&Table::drop().table(Alias::new(table)).build(SqliteQueryBuilder), [])?;
    }
    on.execute_batch(SQL)?;
    for table in lasting {
        bring_back(on, table)?;
    }
    Ok(on.pragma_update(None, VERSION, version())?)
}

/// Has what was set aside of `table` in it again, as far as there is still a column for it.
fn bring_back(on: &Connection, table: &str) -> Result<()> {
    let is = columns(on, table)?;
    let mut both = columns(on, &aside(table))?;
    both.retain(|column| is.contains(column));
    let mut from = Query::select();
    from.columns(both.iter().map(Alias::new)).from(Alias::new(aside(table)));
    let mut back = Query::insert();
    back.into_table(Alias::new(table)).columns(both.iter().map(Alias::new)).select_from(from)?;
    run(on, &back)?;
    Ok(on
        .execute(&Table::drop().table(Alias::new(aside(table))).build(SqliteQueryBuilder), [])
        .map(drop)?)
}

/// What the columns of `table` are called: none when it is not there.
fn columns(on: &Connection, table: &str) -> Result<Vec<String>> {
    let mut query = on.prepare("select name from pragma_table_info(?1)")?;
    Ok(query.query_map([table], |row| row.get(0))?.collect::<Result<_, _>>()?)
}
