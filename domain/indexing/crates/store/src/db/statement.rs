//! Statements as `SQLite` takes them: built, and never written as text.

use anyhow::Result;
use rusqlite::{Connection, Row, params_from_iter, types};
use sea_query::{Expr, IntoIden, Query, QueryStatementWriter, SqliteQueryBuilder, Value};

/// `value`, as `SQLite` has it. Nothing here keeps a number that is larger than it can.
fn plain(value: Value) -> types::Value {
    let whole = |number: Option<i64>| number.map_or(types::Value::Null, types::Value::Integer);
    match value {
        Value::Bool(is) => whole(is.map(i64::from)),
        Value::Int(number) => whole(number.map(i64::from)),
        Value::BigInt(number) => whole(number),
        Value::Unsigned(number) => whole(number.map(i64::from)),
        Value::BigUnsigned(number) => whole(number.and_then(|number| i64::try_from(number).ok())),
        Value::Double(number) => number.map_or(types::Value::Null, types::Value::Real),
        Value::String(text) => text.map_or(types::Value::Null, types::Value::Text),
        Value::Bytes(bytes) => bytes.map_or(types::Value::Null, types::Value::Blob),
        _ => types::Value::Null,
    }
}

/// What `read` makes of each row of `query`.
pub(crate) fn rows<T>(
    on: &Connection,
    query: &impl QueryStatementWriter,
    read: impl Fn(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let (text, values) = query.build(SqliteQueryBuilder);
    let mut query = on.prepare_cached(&text)?;
    let values = params_from_iter(values.into_iter().map(plain));
    Ok(query.query_map(values, read)?.collect::<Result<_, _>>()?)
}

/// Has `change` made.
pub(crate) fn run(on: &Connection, change: &impl QueryStatementWriter) -> Result<()> {
    let (text, values) = change.build(SqliteQueryBuilder);
    on.prepare_cached(&text)?.execute(params_from_iter(values.into_iter().map(plain)))?;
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
    for row in rows {
        add.execute(params_from_iter(row.map(plain)))?;
    }
    Ok(())
}
