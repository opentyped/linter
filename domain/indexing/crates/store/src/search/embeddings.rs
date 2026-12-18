use std::collections::HashSet;

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Func, Iden, Order, Query};

use super::{Digest, Encoder, TextMap};
use crate::{
    code::{Declaration, DeclarationColumn, FileColumn},
    database::{fill, rows, run},
};

/// What the texts of the declarations mean, each a vector a model made, kept by the digest of the text, on a
/// connection to the file they are in.
pub(crate) struct Embeddings<'a> {
    on: &'a Connection,
}

impl<'a> From<&'a Connection> for Embeddings<'a> {
    fn from(on: &'a Connection) -> Self {
        Self { on }
    }
}

/// A vector, as `SQLite` has it.
fn bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|number| number.to_le_bytes()).collect()
}

impl Embeddings<'_> {
    /// The `max` declarations whose text means the most nearly what `vector` does, as `model` made it, the
    /// nearest first.
    pub(crate) fn rank(&self, model: &str, vector: &[f32], max: u32) -> Result<Vec<Declaration>> {
        let far = Func::cust("vec_distance_cosine")
            .arg(Expr::col((EmbeddingColumn::Table, EmbeddingColumn::Vector)))
            .arg(bytes(vector));
        let (declaration, file) = (DeclarationColumn::Table, FileColumn::Table);
        let query = Query::select()
            .columns(Declaration::columns(declaration, file))
            .from(EmbeddingColumn::Table)
            .inner_join(
                declaration,
                Expr::col((declaration, DeclarationColumn::Digest))
                    .equals((EmbeddingColumn::Table, EmbeddingColumn::Digest)),
            )
            .inner_join(file, DeclarationColumn::in_file())
            .and_where(Expr::col((EmbeddingColumn::Table, EmbeddingColumn::Model)).eq(model))
            .order_by_expr(far.into(), Order::Asc)
            .order_by((declaration, DeclarationColumn::Id), Order::Asc)
            .limit(max.into())
            .take();
        rows(self.on, &query, |row| Declaration::read(row, 0))
    }

    /// Has there be one of each of `texts`, by what `encoder` makes, and of no text a declaration no longer
    /// has: those it made before are kept, and it is given only the others.
    pub(crate) fn update(&self, encoder: &impl Encoder, texts: &TextMap) -> Result<()> {
        let model = encoder.name();
        self.forget(model)?;
        let kept =
            Query::select().column(EmbeddingColumn::Digest).from(EmbeddingColumn::Table).take();
        let kept: HashSet<Digest> = rows(self.on, &kept, |row| row.get(0))?.into_iter().collect();
        let (digests, new): (Vec<Digest>, Vec<String>) = texts
            .into_iter()
            .filter(|(digest, _)| !kept.contains(*digest))
            .map(|(digest, text)| (*digest, (*text).to_owned()))
            .unzip();
        let row = |(digest, vector): (Digest, Vec<f32>)| {
            [digest.into(), model.into(), bytes(&vector).into()]
        };
        let columns = [EmbeddingColumn::Digest, EmbeddingColumn::Model, EmbeddingColumn::Vector];
        let made = digests.into_iter().zip(encoder.vectors(&new));
        fill(self.on, EmbeddingColumn::Table, columns, made.map(row))
    }

    /// Forgets those another model than `model` made, and those of a text no declaration has.
    fn forget(&self, model: &str) -> Result<()> {
        let digest = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Digest));
        let there = Query::select()
            .expr(digest())
            .from(DeclarationColumn::Table)
            .and_where(digest().is_not_null())
            .take();
        let gone = Expr::col(EmbeddingColumn::Digest).not_in_subquery(there);
        let other = Expr::col(EmbeddingColumn::Model).ne(model);
        run(self.on, Query::delete().from_table(EmbeddingColumn::Table).and_where(other.or(gone)))
    }
}

/// The table vectors are kept in, and its columns.
#[derive(Clone, Copy, Iden)]
#[iden = "embedding"]
enum EmbeddingColumn {
    Table,
    /// What the text is known by.
    Digest,
    /// What made it.
    Model,
    Vector,
}
