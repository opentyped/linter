//! The words of each declaration, as a full-text index has them: what has a word is found by it.

use std::collections::BTreeSet;

use anyhow::Result;
use graph::{Document, Terms};
use rusqlite::Connection;
use sea_query::{
    Expr, ExprTrait as _, Iden, IntoIden as _, Order, Query, extension::sqlite::SqliteBinOper,
};

use crate::{
    code::{Declaration, DeclarationColumn, FileColumn},
    db::{Database, fill, rows, run},
};

/// All of them.
pub(crate) struct Postings<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Postings<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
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
            .columns(Declaration::columns(&declaration.into_iden(), &file.into_iden()))
            .from(PostingColumn::Table)
            .inner_join(
                declaration,
                Expr::col((declaration, DeclarationColumn::Id))
                    .equals((PostingColumn::Table, PostingColumn::Rowid)),
            )
            .inner_join(
                file,
                Expr::col((file, FileColumn::Id)).equals((declaration, DeclarationColumn::File)),
            )
            .and_where(Expr::col(PostingColumn::Itself).binary(SqliteBinOper::Match, any))
            .order_by((PostingColumn::Table, PostingColumn::Rank), Order::Asc)
            .order_by((PostingColumn::Table, PostingColumn::Rowid), Order::Asc)
            .limit(max.into())
            .take();
        self.database.read(|on| rows(on, &query, |row| Declaration::read(row, 0)))
    }

    /// Has the words of `documents`, as often as each counts, be all there are.
    pub(crate) fn replace(on: &Connection, documents: &[Document]) -> Result<()> {
        let mut clear = Query::insert();
        clear.into_table(PostingColumn::Table).columns([PostingColumn::Itself]);
        clear.values(["delete-all".into()])?;
        run(on, &clear)?;
        let row = |one: &Document| {
            let words: Vec<String> = one.terms().into_iter().collect();
            [one.node.into(), words.join(" ").into()]
        };
        let columns = [PostingColumn::Rowid, PostingColumn::Words];
        fill(on, PostingColumn::Table, columns, documents.iter().map(row))
    }
}

/// The table words are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "posting"]
enum PostingColumn {
    Table,
    /// The declaration.
    Rowid,
    Words,
    /// How good a match is, the least the best.
    Rank,
    /// The table itself, as it is told what to do.
    #[iden = "posting"]
    Itself,
}
