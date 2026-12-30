//! Rank short documents and return the passage that made each result relevant.
//! The caller owns IDs, filters, freshness and the metadata returned with each hit.
use super::{
    encoder::Encoder,
    query::{Query, Weights, terms},
    record::{Record, split_passage},
    vectors::Vectors,
};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 6;

/// A document or annotation with the evidence observed for this request.
#[derive(Serialize)]
pub(crate) struct Reviewed<T> {
    #[serde(flatten)]
    pub(crate) target: T,
    pub(crate) stale: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) workflow_id: Option<i64>,
}

/// The best passages with their current metadata.
#[derive(Serialize)]
pub struct Matches<T> {
    ranking: &'static str,
    matches: Vec<Hit<T>>,
}

#[derive(Serialize)]
struct Hit<T> {
    #[serde(flatten)]
    metadata: T,
    excerpt: String,
}

/// Rank the caller's current selection against the project's shared passage cache.
#[derive(Clone, Copy)]
pub struct Ranker {
    limit: usize,
}

impl Default for Ranker {
    fn default() -> Self {
        Self::new()
    }
}

impl Ranker {
    /// Start a search without pinning a connection or a previous selection.
    #[must_use]
    pub const fn new() -> Self {
        Self { limit: LIMIT }
    }

    /// Limit results after applying any freshness filter.
    #[must_use]
    pub const fn with_limit(limit: usize) -> Self {
        Self { limit }
    }

    /// Return up to the configured number of matches in descending relevance, breaking ties in input order.
    ///
    /// # Errors
    /// If the encoder does not return one vector per passage.
    pub fn search<T>(&self, query: &Query<'_>, records: Vec<Record<T>>) -> Result<Matches<T>> {
        let corpus = Corpus::new(&records, query)?;
        Ok(corpus.search(query, records, self.limit))
    }

    // Without a freshness filter only the winners need live file evidence. With
    // a filter, check all relevant candidates before limiting the result.
    pub(crate) fn reviewed<T, U>(
        self,
        query: &Query<'_>,
        records: Vec<Record<T>>,
        stale: Option<bool>,
        observe: impl FnOnce(Vec<T>) -> Result<Vec<Reviewed<U>>>,
    ) -> Result<Matches<Reviewed<U>>> {
        let corpus = Corpus::new(&records, query)?;
        let limit = if stale.is_some() { records.len() } else { self.limit };
        let Matches { ranking, matches } = corpus.search(query, records, limit);
        let (rows, excerpts): (Vec<_>, Vec<_>) =
            matches.into_iter().map(|h| (h.metadata, h.excerpt)).unzip();
        let live = observe(rows)?;
        ensure!(live.len() == excerpts.len(), Error::internal("missing search evidence"));
        let matches = live
            .into_iter()
            .zip(excerpts)
            .filter(|(row, _)| stale.is_none_or(|value| row.stale == value))
            .take(self.limit)
            .map(|(metadata, excerpt)| Hit { metadata, excerpt })
            .collect();
        Ok(Matches { ranking, matches })
    }
}

struct Corpus {
    entries: Vec<IndexedText>,
    frequency: BTreeMap<String, u32>,
}

impl Corpus {
    fn new<T>(records: &[Record<T>], query: &Query<'_>) -> Result<Self> {
        let entries = records.iter().map(IndexedText::new).collect::<Vec<_>>();
        let mut frequency = BTreeMap::new();
        for word in entries.iter().flat_map(|entry| &entry.words) {
            *frequency.entry(word.clone()).or_default() += 1;
        }
        let mut corpus = Self { entries, frequency };
        if let Some(model) = query.encoder {
            corpus.embed(model, query.cache)?;
        }
        Ok(corpus)
    }

    fn search<T>(&self, query: &Query<'_>, records: Vec<Record<T>>, limit: usize) -> Matches<T> {
        let mut terms = query.weights(&self.frequency);
        terms.hybrid &= self.entries.iter().flat_map(|e| &e.passages).any(|p| !p.vector.is_empty());
        let mut scores: Vec<_> = self
            .entries
            .iter()
            .zip(records)
            .filter_map(|(entry, record)| {
                let (score, excerpt) = entry.rank(query, &terms)?;
                Some((score, record.metadata, excerpt))
            })
            .collect();
        scores.sort_by(|a, b| b.0.total_cmp(&a.0));
        let ranking = if terms.hybrid { "hybrid" } else { "text" };
        let matches = scores
            .into_iter()
            .take(limit)
            .map(|(_, metadata, text)| Hit { metadata, excerpt: text.to_owned() })
            .collect();
        Matches { ranking, matches }
    }

    fn embed(&mut self, model: &dyn Encoder, cache: Option<&Connection>) -> Result<()> {
        let mut unique = BTreeMap::<&str, Vec<&mut Vec<f32>>>::new();
        for passage in self.entries.iter_mut().flat_map(|entry| &mut entry.passages) {
            unique.entry(&passage.text).or_default().push(&mut passage.vector);
        }
        let vectors = if let Some(on) = cache {
            let cache = Vectors::from(on);
            unique
                .keys()
                .map(|text| Ok(cache.cached(text)?.unwrap_or_default()))
                .collect::<Result<Vec<_>>>()?
        } else {
            let texts = unique.keys().map(|text| (*text).to_owned()).collect::<Vec<_>>();
            model.batch(&texts)?
        };
        for (slots, vector) in unique.into_values().zip(vectors) {
            for slot in slots {
                slot.clone_from(&vector);
            }
        }
        Ok(())
    }
}

struct IndexedText {
    id: String,
    words: BTreeSet<String>,
    passages: Vec<Passage>,
}

impl IndexedText {
    fn new<T>(record: &Record<T>) -> Self {
        let passages = record.passages().into_iter().map(Passage::new).collect::<Vec<_>>();
        let words = passages.iter().flat_map(|p| p.words.iter().cloned()).collect();
        Self { id: record.id.clone(), words, passages }
    }

    fn rank(&self, query: &Query<'_>, weights: &Weights<'_>) -> Option<(f64, &str)> {
        let (heading, body) = self.passages.split_first()?;
        let (best, passage) = body
            .iter()
            .map(|p| (p.score(query, weights), p))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0., heading));
        let title = heading.score(query, weights);
        let evidence = if title > best || best == 0.0 { heading } else { passage };
        let score = self.relevance(weights, title, best);
        let score = if self.id.eq_ignore_ascii_case(&query.text) { 10.0 } else { score };
        (score >= weights.threshold(body.len())).then_some((score, split_passage(&evidence.text).0))
    }

    fn relevance(&self, weights: &Weights<'_>, title: f64, best: f64) -> f64 {
        // A specific heading is useful evidence even in a long document.
        let relevance = (best * 0.8 + title * 0.2).max(0.9 * title);
        relevance
            + 0.6 * weights.coverage(&self.words)
            + 0.5 * weights.coverage(&self.passages[0].words)
    }
}

struct Passage {
    text: String,
    words: BTreeSet<String>,
    vector: Vec<f32>,
}

impl Passage {
    fn new(text: String) -> Self {
        Self { words: terms(&text), text, vector: Vec::new() }
    }

    fn score(&self, query: &Query<'_>, weights: &Weights<'_>) -> f64 {
        // The local model returns unit vectors, so their dot product is cosine similarity.
        let cosine: f64 =
            self.vector.iter().zip(&query.vector).map(|(a, b)| f64::from(*a) * f64::from(*b)).sum();
        let lexical = weights.coverage(&self.words);
        lexical + 1.7 * cosine.max(0.0)
    }
}
