use std::collections::BTreeSet;

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Iden, Order, Query, extension::sqlite::SqliteBinOper};

use super::Terms;
use crate::Document;
use crate::{
    code::{Declaration, DeclarationColumn, FileColumn},
    database::{fill, rows, run},
};

/// The words of each declaration, as a full-text index has them, on a connection to the file they are in.
pub(crate) struct Postings<'a> {
    on: &'a Connection,
}

impl<'a> From<&'a Connection> for Postings<'a> {
    fn from(on: &'a Connection) -> Self {
        Self { on }
    }
}

impl Postings<'_> {
    /// What has words of `question`, the `max` that have them most first: the rarer the words are, and the more
    /// often they are there.
    pub(crate) fn rank(&self, question: &str, max: u32) -> Result<Vec<Declaration>> {
        let words: BTreeSet<String> = Terms::of(question).into_iter().collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        // Each is a word as it is: `OR` and `NOT` too. Small letters would be one more word.
        let any = words.iter().map(|word| format!("\"{word}\"")).collect::<Vec<_>>().join(" OR ");
        let (declaration, file) = (DeclarationColumn::Table, FileColumn::Table);
        let query = Query::select()
            .columns(Declaration::columns(declaration, file))
            .from(PostingColumn::Table)
            .inner_join(
                declaration,
                Expr::col((declaration, DeclarationColumn::Id))
                    .equals((PostingColumn::Table, PostingColumn::Rowid)),
            )
            .inner_join(file, DeclarationColumn::in_file())
            .and_where(Expr::col(PostingColumn::Itself).binary(SqliteBinOper::Match, any))
            .order_by((PostingColumn::Table, PostingColumn::Rank), Order::Asc)
            .order_by((PostingColumn::Table, PostingColumn::Rowid), Order::Asc)
            .limit(max.into())
            .take();
        rows(self.on, &query, |row| Declaration::read(row, 0))
    }

    /// Has the words of `documents`, as often as each counts, be all there are.
    pub(crate) fn replace(&self, documents: &[Document]) -> Result<()> {
        let mut clear = Query::insert();
        clear.into_table(PostingColumn::Table).columns([PostingColumn::Itself]);
        clear.values(["delete-all".into()])?;
        run(self.on, &clear)?;
        let row = |one: &Document| {
            let words: Vec<String> = Terms::from(one).into_iter().collect();
            [u32::from(one.declaration).into(), words.join(" ").into()]
        };
        let columns = [PostingColumn::Rowid, PostingColumn::Words];
        fill(self.on, PostingColumn::Table, columns, documents.iter().map(row))
    }
}

/// The table words are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "code_posting"]
enum PostingColumn {
    Table,
    /// The declaration.
    Rowid,
    Words,
    /// How good a match is, the least the best.
    Rank,
    /// The table itself, as it is told what to do.
    #[iden = "code_posting"]
    Itself,
}
