use anyhow::Result;
use rusqlite::{Connection, OptionalExtension as _};
use sea_query::{Expr, ExprTrait as _, Func, Iden, Order, Query};
use serde_json::Value;

use super::{
    digest::Digest,
    digests::{CODE, DigestMap},
    encoder::{Encoder, normalize},
};
use crate::{
    code::{Declaration, DeclarationColumn, FileColumn},
    database::rows,
};

/// Shared project vectors keyed by the exact input text.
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
    /// The `max` declarations whose text means the most nearly what `vector` does, the
    /// nearest first.
    pub(crate) fn rank(&self, vector: &[f32], max: u32) -> Result<Vec<Declaration>> {
        if vector.iter().all(|&x| x == 0.0) {
            return Ok(vec![]);
        }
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
            .and_where(Expr::expr(far.clone()).is_not_null())
            .order_by_expr(far.into(), Order::Asc)
            .order_by((declaration, DeclarationColumn::Id), Order::Asc)
            .limit(max.into())
            .take();
        rows(self.on, &query, |row| Declaration::read(row, 0))
    }

    pub(crate) fn code(&self, encoder: Option<&impl Encoder>, inputs: DigestMap) -> Result<()> {
        self.replace(&CODE, encoder.map(|model| -> &dyn Encoder { model }), inputs)?;
        Ok(())
    }

    /// The caller holds the write transaction throughout the read, merge and prune.
    pub(crate) fn replace(
        &self,
        kinds: &[&str],
        encoder: Option<&dyn Encoder>,
        mut inputs: DigestMap,
    ) -> Result<usize> {
        let changes = self.changes(kinds, &mut inputs)?;
        let mut prune = self.on.prepare("DELETE FROM embedding WHERE digest = ?1")?;
        let mut merge = self.on.prepare("UPDATE embedding SET sources = ?2 WHERE digest = ?1")?;
        for (digest, sources) in changes {
            if sources == "[]" {
                prune.execute([digest.bytes()])?;
            } else {
                merge.execute((digest.bytes(), sources))?;
            }
        }
        let Some(model) = encoder else { return Ok(0) };
        self.insert(model, inputs)
    }

    // Finish the scan before changing the table it walks. Only new texts remain in inputs.
    fn changes(&self, kinds: &[&str], inputs: &mut DigestMap) -> Result<Vec<(Digest, String)>> {
        let mut select = self.on.prepare("SELECT digest, sources FROM embedding")?;
        let mut rows = select.query([])?;
        // Sources are written with serde_json. Skip unrelated origins without allocating
        // a JSON tree for every declaration in the code index on a knowledge search.
        let names = kinds.iter().map(serde_json::to_string).collect::<Result<Vec<_>, _>>()?;
        let mut changes = vec![];
        while let Some(row) = rows.next()? {
            let digest = row.get::<_, Digest>(0)?;
            let original = row.get_ref(1)?.as_str()?;
            let incoming = inputs.take_sources(digest);
            if incoming.is_none() && !names.iter().any(|name| original.contains(name)) {
                continue;
            }
            if let Some(origins) = &incoming
                && origins.len() == 1
                && serde_json::to_string(origins)? == original
            {
                continue;
            }
            let mut sources: Vec<Value> = serde_json::from_str(original)?;
            sources.retain(|source| {
                !source["kind"].as_str().is_some_and(|kind| kinds.contains(&kind))
            });
            if let Some(origins) = incoming {
                sources.extend(origins);
            }
            let updated = serialize(sources)?;
            if updated != original {
                changes.push((digest, updated));
            }
        }
        Ok(changes)
    }

    fn insert(&self, model: &dyn Encoder, inputs: DigestMap) -> Result<usize> {
        let mut insert = self.on.prepare(
            "INSERT INTO embedding(digest, content, vector, sources) VALUES (?1, ?2, ?3, ?4)",
        )?;
        let (texts, origins): (Vec<_>, Vec<_>) = inputs
            .missing()
            .map(|(digest, input)| (input.content, (digest, input.sources)))
            .unzip();
        let vectors = model.batch(&texts)?;
        for ((text, (digest, sources)), vector) in texts.iter().zip(origins).zip(vectors) {
            insert.execute((digest.bytes(), text, bytes(&vector), serialize(sources)?))?;
        }
        Ok(texts.len())
    }

    pub(crate) fn cached(&self, text: &str) -> Result<Option<Vec<f32>>> {
        let mut query = self.on.prepare_cached("SELECT vector FROM embedding WHERE digest = ?1")?;
        let found = query
            .query_row([Digest::of(text).bytes()], |row| row.get::<_, Vec<u8>>(0))
            .optional()?;
        found.as_deref().map(decode).transpose()
    }
}

fn serialize(mut sources: Vec<Value>) -> Result<String> {
    if sources.len() > 1 {
        sources.sort_by_cached_key(Value::to_string);
        sources.dedup();
    }
    Ok(serde_json::to_string(&sources)?)
}

pub(crate) fn decode(bytes: &[u8]) -> Result<Vec<f32>> {
    let (floats, tail) = bytes.as_chunks::<4>();
    anyhow::ensure!(tail.is_empty(), error::Error::internal("invalid vector length"));
    let mut vector = floats.iter().copied().map(f32::from_le_bytes).collect::<Vec<_>>();
    normalize(&mut vector)?;
    Ok(vector)
}

#[derive(Clone, Copy, Iden)]
#[iden = "embedding"]
enum EmbeddingColumn {
    Table,
    Digest,
    Vector,
}
