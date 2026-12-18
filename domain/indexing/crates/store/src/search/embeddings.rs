//! What texts mean, as vectors a model made of them: the nearer two are, the more alike.

use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Func, Iden, IntoIden as _, Order, Query};

use super::Encoder;
use crate::{
    code::{Declaration, DeclarationColumn, Digest, FileColumn},
    db::{Database, fill, rows, run},
};

/// All of them, of the texts known by their digest.
pub(crate) struct Embeddings<'a> {
    database: &'a Database,
}

impl<'a> From<&'a Database> for Embeddings<'a> {
    fn from(database: &'a Database) -> Self {
        Self { database }
    }
}

/// A vector, as `SQLite` has it.
fn bytes(vector: &[f32]) -> Vec<u8> {
    vector.iter().flat_map(|number| number.to_le_bytes()).collect()
}

impl Embeddings<'_> {
    /// The `max` declarations whose text means the most nearly what `vector` does, as `model` made it, the
    /// nearest first.
    pub(crate) fn find_nearest(
        &self,
        model: &str,
        vector: &[f32],
        max: u32,
    ) -> Result<Vec<Declaration>> {
        let far = Func::cust("vec_distance_cosine")
            .arg(Expr::col((EmbeddingColumn::Table, EmbeddingColumn::Vector)))
            .arg(bytes(vector));
        let (declaration, file) = (DeclarationColumn::Table, FileColumn::Table);
        let query = Query::select()
            .columns(Declaration::columns(&declaration.into_iden(), &file.into_iden()))
            .from(EmbeddingColumn::Table)
            .inner_join(
                declaration,
                Expr::col((declaration, DeclarationColumn::Digest))
                    .equals((EmbeddingColumn::Table, EmbeddingColumn::Digest)),
            )
            .inner_join(
                file,
                Expr::col((file, FileColumn::Id)).equals((declaration, DeclarationColumn::File)),
            )
            .and_where(Expr::col((EmbeddingColumn::Table, EmbeddingColumn::Model)).eq(model))
            .order_by_expr(far.into(), Order::Asc)
            .order_by((declaration, DeclarationColumn::Id), Order::Asc)
            .limit(max.into())
            .take();
        self.database.read(|on| rows(on, &query, |row| Declaration::read(row, 0)))
    }

    /// Has there be one of each of `texts`, by what `encoder` makes, and of no text a declaration no longer has:
    /// those it made before are kept, and it is given only the others.
    pub(crate) fn update(
        on: &Connection,
        encoder: &impl Encoder,
        texts: &BTreeMap<Digest, &str>,
    ) -> Result<()> {
        let model = encoder.name();
        let other = Expr::col(EmbeddingColumn::Model).ne(model);
        let digest = || Expr::col((DeclarationColumn::Table, DeclarationColumn::Digest));
        let there = Query::select()
            .expr(digest())
            .from(DeclarationColumn::Table)
            .and_where(digest().is_not_null())
            .take();
        let gone = Expr::col(EmbeddingColumn::Digest).not_in_subquery(there);
        run(on, Query::delete().from_table(EmbeddingColumn::Table).and_where(other.or(gone)))?;
        let kept =
            Query::select().column(EmbeddingColumn::Digest).from(EmbeddingColumn::Table).take();
        let kept: HashSet<Digest> = rows(on, &kept, |row| row.get(0))?.into_iter().collect();
        let (digests, new): (Vec<Digest>, Vec<String>) = texts
            .iter()
            .filter(|(digest, _)| !kept.contains(digest))
            .map(|(digest, text)| (*digest, (*text).to_owned()))
            .unzip();
        let row = |(digest, vector): (Digest, Vec<f32>)| {
            [digest.into(), model.into(), bytes(&vector).into()]
        };
        let columns = [EmbeddingColumn::Digest, EmbeddingColumn::Model, EmbeddingColumn::Vector];
        fill(
            on,
            EmbeddingColumn::Table,
            columns,
            digests.into_iter().zip(encoder.vectors(&new)).map(row),
        )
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
