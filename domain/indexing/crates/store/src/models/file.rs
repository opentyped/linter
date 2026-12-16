//! A file of the project.

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct File {
    pub(crate) id: u32,
    /// From the root.
    pub(crate) path: String,
    /// Whether it is test code.
    pub(crate) test: bool,
}

/// Several.
pub(crate) struct Files(pub(crate) Vec<File>);

pub(crate) mod db {
    use anyhow::Result;
    use rusqlite::Connection;
    use sea_query::Query;

    use super::{File, Files};
    use crate::{
        query::{fill, run},
        tables::FileColumn as Column,
    };

    /// Forgets all of them.
    pub(crate) fn clear(on: &Connection) -> Result<()> {
        run(on, Query::delete().from_table(Column::Table))
    }

    /// Keeps `files`.
    pub(crate) fn add(on: &Connection, files: Files) -> Result<()> {
        let row = |File { id, path, test }| [id.into(), path.into(), test.into()];
        let columns = [Column::Id, Column::Path, Column::Test];
        fill(on, Column::Table, columns, files.0.into_iter().map(row))
    }
}
