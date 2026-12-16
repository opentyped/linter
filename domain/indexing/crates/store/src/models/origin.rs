//! What the store was made from: the code as it was, and the tables.

/// One: what it is called, and how it was.
pub(crate) struct Origin {
    pub(crate) name: &'static str,
    pub(crate) value: String,
}

pub(crate) mod db {
    use anyhow::Result;
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, OnConflict, Query};

    use super::Origin;
    use crate::{
        query::{all, run},
        tables::OriginColumn as Column,
    };

    /// Whether `origin` is as it was.
    pub(crate) fn holds(on: &Connection, origin: &Origin) -> Result<bool> {
        let was = Query::select()
            .column(Column::Value)
            .from(Column::Table)
            .and_where(Expr::col(Column::Name).eq(origin.name))
            .take();
        let was: Vec<String> = all(on, &was, |row| row.get(0))?;
        Ok(was.first() == Some(&origin.value))
    }

    /// Keeps `origin` as it is now.
    pub(crate) fn keep(on: &Connection, origin: &Origin) -> Result<()> {
        let mut keep = Query::insert();
        keep.into_table(Column::Table).columns([Column::Name, Column::Value]);
        keep.values([origin.name.into(), origin.value.as_str().into()])?;
        keep.on_conflict(OnConflict::column(Column::Name).update_column(Column::Value).to_owned());
        run(on, &keep)
    }
}
