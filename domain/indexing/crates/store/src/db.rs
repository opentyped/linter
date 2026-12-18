//! The one file the store is kept in: its tables, and who may read and write them when.

mod database;
mod schema;
mod statement;

pub(crate) use database::Database;
pub(crate) use statement::{clear, fill, row, rows, run};
