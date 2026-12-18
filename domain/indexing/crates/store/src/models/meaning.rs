//! What a text means, as a vector: the nearer two are, the more alike.

/// One.
pub(crate) struct Meaning {
    /// What the text is known by.
    pub(crate) text: Vec<u8>,
    pub(crate) vector: Vec<f32>,
}

pub(crate) mod db {
    use anyhow::Result;
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, Func, Order, Query};

    use super::Meaning;
    use crate::{
        Store,
        code::DeclarationColumn as Symbol,
        db::{fill, rows, run},
        models::Hits,
        tables::MeaningColumn as Column,
    };

    /// A vector, as `SQLite` has it.
    fn bytes(vector: &[f32]) -> Vec<u8> {
        vector.iter().flat_map(|number| number.to_le_bytes()).collect()
    }

    /// What means about the same as `vector`, the nearest first.
    pub(crate) fn near(store: &Store, vector: &[f32], max: u32) -> Result<Hits> {
        let far = Func::cust("vec_distance_cosine")
            .arg(Expr::col((Column::Table, Column::Vector)))
            .arg(bytes(vector));
        let is = Expr::col((Symbol::Table, Symbol::Digest)).equals((Column::Table, Column::Text));
        let query = Query::select()
            .columns([(Symbol::Table, Symbol::Id), (Symbol::Table, Symbol::File)])
            .from(Column::Table)
            .inner_join(Symbol::Table, is)
            .order_by_expr(far.into(), Order::Asc)
            .order_by((Symbol::Table, Symbol::Id), Order::Asc)
            .limit(max.into())
            .take();
        store.read(|on| rows(on, &query, |row| Ok((row.get(0)?, row.get(1)?))))
    }

    /// Forgets those of texts that are gone, and those another model than `model` made.
    pub(crate) fn tidy(on: &Connection, model: &str) -> Result<()> {
        let text = Expr::col((Symbol::Table, Symbol::Digest));
        let texts = Query::select()
            .column((Symbol::Table, Symbol::Digest))
            .from(Symbol::Table)
            .and_where(text.is_not_null())
            .take();
        let gone = Expr::col(Column::Text).not_in_subquery(texts);
        let other = Expr::col(Column::Model).ne(model);
        run(on, Query::delete().from_table(Column::Table).and_where(other.or(gone)))
    }

    /// Whether there is one of `text`.
    pub(crate) fn has(on: &Connection, text: &[u8]) -> Result<bool> {
        let query = Query::select()
            .expr(Expr::val(1))
            .from(Column::Table)
            .and_where(Expr::col(Column::Text).eq(text.to_vec()))
            .take();
        Ok(!rows(on, &query, |_| Ok(()))?.is_empty())
    }

    /// Keeps `all`, which `model` made, beside those there are.
    pub(crate) fn add(on: &Connection, model: &str, all: Vec<Meaning>) -> Result<()> {
        let row = |Meaning { text, vector }| [text.into(), model.into(), bytes(&vector).into()];
        let columns = [Column::Text, Column::Model, Column::Vector];
        fill(on, Column::Table, columns, all.into_iter().map(row))
    }
}
