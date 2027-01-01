//! Statements built with sea-query, run on `SQLite`: how their values reach it, and how a line is read back.

use anyhow::{Result, bail};
use position::Line;
use rusqlite::{Connection, ParamsFromIter, Row, params_from_iter, types};
use sea_query::{Expr, IntoIden, Query, QueryStatementWriter, SqliteQueryBuilder, Value};

/// `value`, as `SQLite` has it: of the kinds of value the store gives it, and no other.
fn value(value: Value) -> Result<types::Value> {
    let whole = |number: Option<i64>| number.map_or(types::Value::Null, types::Value::Integer);
    Ok(match value {
        Value::Bool(is) => whole(is.map(i64::from)),
        Value::Int(number) => whole(number.map(i64::from)),
        Value::Unsigned(number) => whole(number.map(i64::from)),
        Value::BigUnsigned(number) => whole(number.map(i64::try_from).transpose()?),
        Value::String(text) => text.map_or(types::Value::Null, types::Value::Text),
        Value::Bytes(bytes) => bytes.map_or(types::Value::Null, types::Value::Blob),
        other => bail!("the store gives SQLite no {other:?}"),
    })
}

/// `values`, as `SQLite` has them.
fn params(values: impl IntoIterator<Item = Value>) -> Result<ParamsFromIter<Vec<types::Value>>> {
    Ok(params_from_iter(values.into_iter().map(value).collect::<Result<Vec<_>>>()?))
}

/// What `read` makes of each row of `query`.
pub(crate) fn rows<T>(
    on: &Connection,
    query: &impl QueryStatementWriter,
    read: impl Fn(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let (text, values) = query.build(SqliteQueryBuilder);
    let mut query = on.prepare_cached(&text)?;
    Ok(query.query_map(params(values)?, read)?.collect::<Result<_, _>>()?)
}

/// What `read` makes of the one row of `query`.
pub(crate) fn row<T>(
    on: &Connection,
    query: &impl QueryStatementWriter,
    read: impl FnOnce(&Row) -> rusqlite::Result<T>,
) -> Result<T> {
    let (text, values) = query.build(SqliteQueryBuilder);
    Ok(on.prepare_cached(&text)?.query_row(params(values)?, read)?)
}

/// The line kept at column `at` of `row`, as its number.
pub(crate) fn line(row: &Row, at: usize) -> rusqlite::Result<Line> {
    row.get::<_, u32>(at).map(Line::from)
}

/// Has `change` made.
pub(crate) fn run(on: &Connection, change: &impl QueryStatementWriter) -> Result<()> {
    let (text, values) = change.build(SqliteQueryBuilder);
    on.prepare_cached(&text)?.execute(params(values)?)?;
    Ok(())
}

/// Adds `rows` to `table`, which have these `columns`.
pub(crate) fn fill<const N: usize>(
    on: &Connection,
    table: impl IntoIden,
    columns: [impl IntoIden; N],
    rows: impl IntoIterator<Item = [Value; N]>,
) -> Result<()> {
    // Built once, with a place for each value, and then filled for every row.
    let mut add = Query::insert();
    add.into_table(table.into_iden()).columns(columns.map(IntoIden::into_iden));
    add.values([const { Value::Int(None) }; N].map(Expr::from))?;
    let mut add = on.prepare(&add.build(SqliteQueryBuilder).0)?;
    let mut bindings = Vec::with_capacity(N);
    for row in rows {
        bindings.clear();
        for entry in row {
            bindings.push(value(entry)?);
        }
        add.execute(params_from_iter(&bindings))?;
    }
    Ok(())
}

/// Has `table` be empty.
pub(crate) fn clear(on: &Connection, table: impl IntoIden) -> Result<()> {
    run(on, Query::delete().from_table(table.into_iden()))
}
