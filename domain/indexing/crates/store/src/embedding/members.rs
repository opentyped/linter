use crate::ranking::{Query, vectors::decode};
use anyhow::Result;
use rusqlite::{Connection, Row};
use serde::Serialize;
use serde_json::Value;

pub(super) const SELECT: &str =
    "SELECT lower(hex(digest)), content, sources, vector FROM embedding ORDER BY digest";

/// A distinct cached text with all of its origins.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Member {
    /// Lowercase SHA-256 of the content.
    pub digest: String,
    /// Exact text submitted to the model.
    pub content: String,
    /// Every code or knowledge location for this text.
    pub sources: Vec<Value>,
    /// Similarity to the query or group centroid.
    pub similarity: f32,
}

impl Member {
    pub(super) fn read(row: &Row<'_>, similarity: f32) -> Result<Self> {
        Ok(Self {
            digest: row.get(0)?,
            content: row.get(1)?,
            sources: serde_json::from_str(row.get_ref(2)?.as_str()?)?,
            similarity,
        })
    }
}

/// Search every origin in the cache by cosine similarity, or by query word
/// coverage without a model. Ties are resolved by digest. For filtered live
/// records, use [`Query::cached`] and [`crate::ranking::Ranker::search`] instead.
///
/// # Errors
/// Unreadable cache, invalid source data or malformed vector.
pub fn rank(on: &Connection, query: &Query<'_>, limit: usize) -> Result<Vec<Member>> {
    let mut hits: Vec<Member> = vec![];
    if limit == 0 || !on.table_exists(None, "embedding")? {
        return Ok(hits);
    }
    let mut statement = on.prepare(SELECT)?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let score = if query.vector.is_empty() {
            query.coverage(row.get_ref(1)?.as_str()?)
        } else {
            cosine(&query.vector, &decode(row.get_ref(3)?.as_blob()?)?)
        };
        if score <= 0.0 {
            continue;
        }
        let at = hits.partition_point(|hit| hit.similarity >= score);
        if at < limit {
            hits.insert(at, Member::read(row, score)?);
            hits.truncate(limit);
        }
    }
    Ok(hits)
}

pub(super) fn cosine(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>().clamp(-1.0, 1.0)
}
