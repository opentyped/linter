//! The tables, as `schema.sql` makes them, and how a file made in another form is made in this one.

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Query, SqliteQueryBuilder, Table};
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

/// The tables there are, as `schema.sql` makes them: what is of others first.
fn tables() -> impl Iterator<Item = &'static str> {
    let starts = ["create table if not exists ", "create virtual table if not exists "];
    SQL.lines().rev().filter_map(move |line| {
        let rest = starts.iter().find_map(|start| line.strip_prefix(start))?;
        rest.split(['(', ' ']).next()
    })
}

/// Has the tables made as `schema.sql` makes them. What lasts comes along, as far as there is still a column
/// for it.
pub(crate) fn remake(on: &Connection) -> Result<()> {
    let aside = |table: &str| format!("{table}_before");
    let mut kept = Vec::new();
    for table in tables() {
        let was = columns(on, table)?;
        if LASTING.contains(&table) && !was.is_empty() {
            on.execute(
                &format!("create temp table {} as select * from {table}", aside(table)),
                [],
            )?;
            kept.push((table, was));
        }
        on.execute(&Table::drop().table(table).if_exists().build(SqliteQueryBuilder), [])?;
    }
    on.execute_batch(SQL)?;
    for (table, mut both) in kept {
        let is = columns(on, table)?;
        both.retain(|column| is.contains(column));
        let mut from = Query::select();
        from.columns(both.clone()).from(aside(table));
        let mut back = Query::insert();
        back.into_table(table).columns(both).select_from(from)?;
        run(on, &back)?;
        on.execute(&Table::drop().table(aside(table)).build(SqliteQueryBuilder), [])?;
    }
    Ok(on.pragma_update(None, VERSION, version())?)
}

/// What the columns of `table` are called: none when it is not there.
fn columns(on: &Connection, table: &str) -> Result<Vec<String>> {
    let mut query = on.prepare("select name from pragma_table_info(?1)")?;
    Ok(query.query_map([table], |row| row.get(0))?.collect::<Result<_, _>>()?)
}
