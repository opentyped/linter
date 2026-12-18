//! What a declaration is known by until the code is read again.

use rusqlite::types::{FromSql, FromSqlResult, ValueRef};
use sea_query::Value;

/// One: of two in a file, the one declared first is the less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

impl FromSql for Id {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        u32::column_result(value).map(Self)
    }
}

impl From<Id> for Value {
    fn from(id: Id) -> Self {
        id.0.into()
    }
}
