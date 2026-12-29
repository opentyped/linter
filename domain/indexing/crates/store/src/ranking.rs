//! Rank short documents and return the passage that made each result relevant.
//! The caller owns IDs, filters, freshness and the metadata returned with each hit.
use crate::Encoder;
use anyhow::{Result, ensure};
use error::Error;
use hash::Sha256;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

const LIMIT: usize = 6;
const PASSAGE: usize = 260;

/// One text with resource-specific metadata. Only the text enters the index.
pub struct Record<T> {
    /// An exact ID match wins.
    pub id: String,
    /// Title or source location.
    pub title: String,
    /// Searchable text, including Markdown.
    pub body: String,
    /// Current details, such as a file's review status.
    pub metadata: T,
}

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

/// One replaceable index per collection. A search never needs a code snapshot.
#[derive(Default)]
pub struct Ranker {
    current: Mutex<Option<Arc<Corpus>>>,
}

impl Ranker {
    /// Start with no indexed text.
    #[must_use]
    pub const fn new() -> Self {
        Self { current: Mutex::new(None) }
    }

    /// Return up to six matches in descending relevance, breaking ties in input order.
    ///
    /// # Errors
    /// If the encoder does not return one vector per passage.
    pub fn search<T>(&self, query: &Query<'_>, records: Vec<Record<T>>) -> Result<Matches<T>> {
        let corpus = self.snapshot(&records, query.encoder)?;
        Ok(corpus.search(query, records, LIMIT))
    }

    // Without a freshness filter only the winners need live file evidence. With
    // a filter, check all relevant candidates before limiting the result.
    pub(crate) fn reviewed<T, U>(
        &self,
        query: &Query<'_>,
        records: Vec<Record<T>>,
        stale: Option<bool>,
        observe: impl FnOnce(Vec<T>) -> Result<Vec<Reviewed<U>>>,
    ) -> Result<Matches<Reviewed<U>>> {
        let corpus = self.snapshot(&records, query.encoder)?;
        let limit = if stale.is_some() { records.len() } else { LIMIT };
        let Matches { ranking, matches } = corpus.search(query, records, limit);
        let (rows, excerpts): (Vec<_>, Vec<_>) =
            matches.into_iter().map(|h| (h.metadata, h.excerpt)).unzip();
        let live = observe(rows)?;
        ensure!(live.len() == excerpts.len(), Error::internal("missing search evidence"));
        let matches = live
            .into_iter()
            .zip(excerpts)
            .filter(|(row, _)| stale.is_none_or(|value| row.stale == value))
            .take(LIMIT)
            .map(|(metadata, excerpt)| Hit { metadata, excerpt })
            .collect();
        Ok(Matches { ranking, matches })
    }

    fn snapshot<T>(
        &self,
        records: &[Record<T>],
        encoder: Option<&dyn Encoder>,
    ) -> Result<Arc<Corpus>> {
        let model = encoder.map_or("", Encoder::name);
        let content =
            records.iter().flat_map(|r| [r.id.as_bytes(), r.title.as_bytes(), r.body.as_bytes()]);
        let key = Sha256::of_parts(std::iter::once(model.as_bytes()).chain(content));
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(active) = &*current
            && active.key == key
        {
            return Ok(Arc::clone(active));
        }
        let next = Arc::new(Corpus::new(key, records, encoder)?);
        *current = Some(Arc::clone(&next));
        drop(current);
        Ok(next)
    }
}

struct Corpus {
    key: Sha256,
    entries: Vec<IndexedText>,
    frequency: BTreeMap<String, u32>,
}

impl Corpus {
    fn new<T>(key: Sha256, records: &[Record<T>], encoder: Option<&dyn Encoder>) -> Result<Self> {
        let entries = records.iter().map(IndexedText::new).collect::<Vec<_>>();
        let mut frequency = BTreeMap::new();
        for word in entries.iter().flat_map(|entry| &entry.words) {
            *frequency.entry(word.clone()).or_default() += 1;
        }
        let mut corpus = Self { key, entries, frequency };
        if let Some(model) = encoder {
            corpus.embed(model)?;
        }
        Ok(corpus)
    }

    fn search<T>(&self, query: &Query<'_>, records: Vec<Record<T>>, limit: usize) -> Matches<T> {
        let terms = query.weights(&self.frequency);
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

    fn embed(&mut self, model: &dyn Encoder) -> Result<()> {
        let texts = self
            .entries
            .iter()
            .flat_map(|e| e.passages.iter().map(|p| p.text.clone()))
            .collect::<Vec<_>>();
        let vectors = model.batch(&texts)?;
        for (passage, vector) in
            self.entries.iter_mut().flat_map(|entry| &mut entry.passages).zip(vectors)
        {
            passage.vector = vector;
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
        let heading = format!("{} {}", record.id, record.title);
        let passages = Self::passages(Passage::new(&heading), record);
        let words = passages.iter().flat_map(|p| p.words.iter().cloned()).collect();
        Self { id: record.id.clone(), words, passages }
    }

    fn passages<T>(heading: Passage, record: &Record<T>) -> Vec<Passage> {
        let mut passages = vec![heading];
        for paragraph in record.body.split("\n\n") {
            if paragraph.starts_with("# ")
                && paragraph.trim_start_matches('#').trim() == record.title.trim()
            {
                continue;
            }
            let text = text::flat(paragraph);
            let mut rest = text.as_str();
            while !rest.is_empty() {
                let (part, tail) = split_passage(rest);
                passages.push(Passage::new(part));
                rest = tail.trim_start();
            }
        }
        passages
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

fn split_passage(text: &str) -> (&str, &str) {
    let Some((end, _)) = text.char_indices().nth(PASSAGE) else { return (text, "") };
    let boundary = text[..end].rfind(' ').filter(|at| *at > 0).unwrap_or(end);
    text.split_at(boundary)
}

struct Passage {
    text: String,
    words: BTreeSet<String>,
    vector: Vec<f32>,
}

impl Passage {
    fn new(text: &str) -> Self {
        Self { text: text::flat(text), words: terms(text), vector: Vec::new() }
    }

    fn score(&self, query: &Query<'_>, weights: &Weights<'_>) -> f64 {
        // The local model returns unit vectors, so their dot product is cosine similarity.
        let cosine: f64 =
            self.vector.iter().zip(&query.vector).map(|(a, b)| f64::from(*a) * f64::from(*b)).sum();
        let lexical = weights.coverage(&self.words);
        lexical + 1.7 * cosine.max(0.0)
    }
}

/// A validated search phrase and its optional local embedding.
pub struct Query<'a> {
    text: String,
    words: BTreeSet<String>,
    vector: Vec<f32>,
    encoder: Option<&'a dyn Encoder>,
}

impl<'a> Query<'a> {
    /// Prepare a phrase for lexical or hybrid ranking.
    ///
    /// # Errors
    /// If the phrase has no words, exceeds 1,024 characters or cannot be encoded.
    pub fn new(phrase: &str, encoder: Option<&'a dyn Encoder>) -> Result<Self> {
        ensure!(
            phrase.chars().count() <= 1024,
            Error::invalid_argument("use at most 1024 characters").at("query")
        );
        let words = Self::words(phrase)?;
        let text = text::flat(phrase).to_lowercase();
        let vector = match encoder {
            Some(model) => model.batch(std::slice::from_ref(&text))?.remove(0),
            None => Vec::new(),
        };
        Ok(Self { text, words, vector, encoder })
    }

    fn words(phrase: &str) -> Result<BTreeSet<String>> {
        let mut words = terms(phrase);
        if words.iter().any(|w| !filler(w)) {
            words.retain(|w| !filler(w));
        }
        ensure!(
            !words.is_empty(),
            Error::invalid_argument("give a search phrase with at least one word").at("query")
        );
        Ok(words)
    }

    fn weights(&self, frequency: &BTreeMap<String, u32>) -> Weights<'_> {
        let per_word = self
            .words
            .iter()
            .map(|word| {
                let count = frequency.get(word).copied().unwrap_or(1);
                (word.as_str(), 1.0 / f64::from(count).sqrt().sqrt())
            })
            .collect::<Vec<_>>();
        let total = per_word.iter().map(|(_, weight)| weight).sum();
        Weights { per_word, total, hybrid: self.encoder.is_some() }
    }
}

struct Weights<'a> {
    per_word: Vec<(&'a str, f64)>,
    total: f64,
    hybrid: bool,
}

impl Weights<'_> {
    fn threshold(&self, passages: usize) -> f64 {
        // Long documents have more chances for a passing resemblance in one passage.
        let count = u32::try_from(passages).unwrap_or(u32::MAX);
        if self.hybrid { 0.39 + 0.05 * f64::from(count).ln_1p() } else { 0.23 }
    }

    fn coverage(&self, words: &BTreeSet<String>) -> f64 {
        let coverage = self
            .per_word
            .iter()
            .filter(|(word, _)| words.contains(*word))
            .map(|(_, value)| value)
            .sum::<f64>()
            / self.total;
        if self.hybrid { 0.85 * coverage * coverage.sqrt() } else { coverage }
    }
}

// Treat common question words as context for the encoder, not keyword evidence.
fn filler(word: &str) -> bool {
    const COMMON: &str = "a an the at by to in for from of and or is do does are if how what when \
        where who which why can should i it on with this that my me we you";
    COMMON.split_ascii_whitespace().any(|term| term == word)
}

fn terms(text: &str) -> BTreeSet<String> {
    text::words(text)
        .into_iter()
        .map(|mut word| {
            if word.len() > 4 && word.ends_with("ies") {
                word.truncate(word.len() - 3);
                word.push('y');
            } else if word != "does"
                && word.len() > 3
                && word.ends_with('s')
                && !["ss", "us", "is"].iter().any(|end| word.ends_with(end))
            {
                word.pop();
            }
            word
        })
        .collect()
}
