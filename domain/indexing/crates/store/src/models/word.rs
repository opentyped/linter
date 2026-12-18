//! The words something is written in.

/// Those of one symbol.
pub(crate) struct Words {
    pub(crate) symbol: u32,
    /// As often as each counts.
    pub(crate) words: Vec<String>,
}

pub(crate) mod db {
    use std::collections::BTreeSet;

    use anyhow::Result;
    use graph::Terms;
    use rusqlite::Connection;
    use sea_query::{Expr, ExprTrait as _, Order, Query, extension::sqlite::SqliteBinOper};

    use super::Words;
    use crate::{
        Store,
        code::DeclarationColumn as Symbol,
        db::{fill, rows, run},
        models::Hits,
        tables::WordColumn as Column,
    };

    /// What has words of `question`, the most first: the rarer they are, and the more often they are there.
    pub(crate) fn about(store: &Store, question: &str, max: u32) -> Result<Hits> {
        let words: BTreeSet<String> = Terms::of(question).into_iter().collect();
        let words: Vec<String> = words.iter().map(|word| format!("\"{word}\"")).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        // Small letters would be one more word.
        let any = words.join(" OR ");
        let is = Expr::col((Symbol::Table, Symbol::Id)).equals((Column::Table, Column::Rowid));
        let query = Query::select()
            .columns([(Symbol::Table, Symbol::Id), (Symbol::Table, Symbol::File)])
            .from(Column::Table)
            .inner_join(Symbol::Table, is)
            .and_where(Expr::col(Column::Itself).binary(SqliteBinOper::Match, any))
            .order_by((Column::Table, Column::Rank), Order::Asc)
            .order_by((Column::Table, Column::Rowid), Order::Asc)
            .limit(max.into())
            .take();
        store.read(|on| rows(on, &query, |row| Ok((row.get(0)?, row.get(1)?))))
    }

    /// Keeps `all`, and nothing else.
    pub(crate) fn replace(on: &Connection, all: &[Words]) -> Result<()> {
        let mut clear = Query::insert();
        clear.into_table(Column::Table).columns([Column::Itself]).values(["delete-all".into()])?;
        run(on, &clear)?;
        let row = |Words { symbol, words }: &Words| [(*symbol).into(), words.join(" ").into()];
        fill(on, Column::Table, [Column::Rowid, Column::Text], all.iter().map(row))
    }
}
