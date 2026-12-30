use super::{
    cache::project,
    digests::DigestMap,
    encoder::Encoder,
    record::{CATALOG, Record},
    vectors::Vectors,
};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// A validated search phrase and its optional local embedding.
#[derive(Clone)]
pub struct Query<'a> {
    pub(super) text: String,
    words: BTreeSet<String>,
    pub(crate) vector: Vec<f32>,
    pub(super) encoder: Option<&'a dyn Encoder>,
    pub(super) cache: Option<&'a Connection>,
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
        let mut vector = match encoder {
            Some(model) => model.batch(std::slice::from_ref(&text))?.remove(0),
            None => Vec::new(),
        };
        if vector.iter().all(|&value| value == 0.0) {
            vector.clear();
        }
        Ok(Self { text, words, vector, encoder, cache: None })
    }

    /// Reconcile all definitions before searching a possibly filtered catalog.
    ///
    /// # Errors
    /// An unreadable cache, failed encoding or search error.
    pub fn catalog<T, U>(
        &self,
        root: &Path,
        records: Vec<Record<T>>,
        search: impl FnOnce(&Query<'_>) -> Result<U>,
    ) -> Result<U> {
        self.reconciled(
            root,
            CATALOG,
            move || Ok((DigestMap::records(CATALOG, &records), ())),
            |query, _| search(query),
        )
    }

    pub(crate) fn reconciled<T, U>(
        &self,
        root: &Path,
        kind: &str,
        snapshot: impl FnOnce() -> Result<(DigestMap, T)>,
        search: impl FnOnce(&Query<'_>, Option<T>) -> Result<U>,
    ) -> Result<U> {
        // Explicit cached queries are read-only and may use a caller's snapshot.
        if self.cache.is_some() {
            return search(self, None);
        }
        let Some(db) = project(root, self.encoder)? else { return search(self, None) };
        // Observe the complete kind once, before taking the write lock. Rank the
        // same snapshot even when the caller filters out some of its origins.
        let (inputs, records) = snapshot()?;
        db.replace_index(|on| {
            Vectors::from(on).replace(&[kind], self.encoder, inputs)?;
            Ok(())
        })?;
        db.read(|on| search(&Query { cache: Some(on), ..self.clone() }, Some(records)))
    }

    /// Use the shared cache without mutating it. Missing passages remain searchable by text.
    ///
    /// # Errors
    /// Invalid phrase, inaccessible database or query encoding failure.
    pub fn cached(
        phrase: &str,
        encoder: Option<&'a dyn Encoder>,
        on: &'a Connection,
    ) -> Result<Self> {
        let available = encoder.is_some() && on.table_exists(None, "embedding")?;
        let mut query = Self::new(phrase, encoder.filter(|_| available))?;
        query.cache = Some(on);
        Ok(query)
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

    pub(crate) fn coverage(&self, content: &str) -> f32 {
        let words = terms(content);
        // The query is bounded to 1024 characters.
        let count = self.words.intersection(&words).count() as u16;
        f32::from(count) / f32::from(self.words.len() as u16)
    }

    pub(super) fn weights(&self, frequency: &BTreeMap<String, u32>) -> Weights<'_> {
        let per_word = self
            .words
            .iter()
            .map(|word| {
                let count = frequency.get(word).copied().unwrap_or(1);
                (word.as_str(), 1.0 / f64::from(count).sqrt().sqrt())
            })
            .collect::<Vec<_>>();
        let total = per_word.iter().map(|(_, weight)| weight).sum();
        Weights { per_word, total, hybrid: !self.vector.is_empty() }
    }
}

pub(super) struct Weights<'a> {
    per_word: Vec<(&'a str, f64)>,
    total: f64,
    pub(super) hybrid: bool,
}

impl Weights<'_> {
    pub(super) fn threshold(&self, passages: usize) -> f64 {
        // Long documents have more chances for a passing resemblance in one passage.
        let count = u32::try_from(passages).unwrap_or(u32::MAX);
        if self.hybrid { 0.39 + 0.05 * f64::from(count).ln_1p() } else { 0.23 }
    }

    pub(super) fn coverage(&self, words: &BTreeSet<String>) -> f64 {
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

pub(super) fn terms(text: &str) -> BTreeSet<String> {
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
