use std::collections::HashSet;

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Func, Iden, Order, Query};

use super::{Digest, DigestMap, Encoder};
use crate::{
    code::{Declaration, DeclarationColumn, FileColumn},
    database::{fill, rows, run},
};

/// What the texts of the declarations mean, each a vector a model made, kept by the digest of the text, on a
/// connection to the file they are in.
pub(crate) struct Vectors<'a> {
    on: &'a Connection,
}

impl<'a> From<&'a Connection> for Vectors<'a> {
    fn from(on: &'a Connection) -> Self {
        Self { on }
    }
}

/// A vector, as `SQLite` has it.
fn bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|number| number.to_le_bytes()).collect()
}

impl Vectors<'_> {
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

    /// Prune on every snapshot. Only the active encoder can replace a different model.
    pub(crate) fn update(
        &self,
        encoder: Option<&impl Encoder>,
        documents: &DigestMap<'_>,
    ) -> Result<()> {
        self.forget(encoder.map(Encoder::name))?;
        let Some(encoder) = encoder else { return Ok(()) };
        let model = encoder.name();
        let kept =
            Query::select().column(EmbeddingColumn::Digest).from(EmbeddingColumn::Table).take();
        let kept: HashSet<Digest> = rows(self.on, &kept, |row| row.get(0))?.into_iter().collect();
        let (digests, new): (Vec<Digest>, Vec<String>) = documents
            .missing(&kept)
            .into_iter()
            .map(|(digest, text)| (digest, text.to_owned()))
            .unzip();
        if new.is_empty() {
            return Ok(());
        }
        let vectors = encoder.vectors(&new);
        anyhow::ensure!(
            vectors.len() == new.len(),
            error::Error::internal("unexpected number of search vectors")
        );
        let row = |(digest, vector): (Digest, Vec<f32>)| {
            [digest.into(), model.into(), bytes(&vector).into()]
        };
        let columns = [EmbeddingColumn::Digest, EmbeddingColumn::Model, EmbeddingColumn::Vector];
        let made = digests.into_iter().zip(vectors);
        fill(self.on, EmbeddingColumn::Table, columns, made.map(row))
    }

    /// A missing encoder leaves the model of each surviving vector unchanged.
    fn forget(&self, model: Option<&str>) -> Result<()> {
        let digest = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Digest));
        let there = Query::select()
            .expr(digest())
            .from(DeclarationColumn::Table)
            .and_where(digest().is_not_null())
            .take();
        let gone = Expr::col(EmbeddingColumn::Digest).not_in_subquery(there);
        let discard = match model {
            Some(active) => gone.or(Expr::col(EmbeddingColumn::Model).ne(active)),
            None => gone,
        };
        run(self.on, Query::delete().from_table(EmbeddingColumn::Table).and_where(discard))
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
