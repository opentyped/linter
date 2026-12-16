//! Code by the words in it: what is about a question, and what is like something.
//!
//! How alike two texts are is a ranking: it is shown, and nothing is judged by it.

use std::collections::{BTreeMap, HashMap};

use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use rust_stemmers::{Algorithm, Stemmer};

use crate::Text;

/// How soon more of one word says no more, and how much a long text is held to be about less:
/// <https://en.wikipedia.org/wiki/Okapi_BM25>, as it is commonly used.
const K: f64 = 1.2;
const B: f64 = 0.75;

/// How often the name of something counts as said in it.
const NAMED: u32 = 3;

/// The words of a project's code, by the declarations they are in.
pub struct Words {
    /// The node of each text.
    texts: Vec<u32>,
    /// How many words each has.
    lengths: Vec<f64>,
    /// Each word of each, and how often.
    counts: Vec<Vec<(u32, u32)>>,
    /// The number of each word.
    numbers: HashMap<String, u32>,
    /// The texts each word is in, and how often.
    places: Vec<Vec<(u32, u32)>>,
}

impl Words {
    /// Those of `texts`.
    #[must_use]
    pub fn of(texts: &[Text]) -> Self {
        let words = |text: &Text| {
            let mut words = BTreeMap::new();
            count(&text.text, 1, &mut words);
            count(&text.name, NAMED, &mut words);
            words
        };
        let counted: Vec<BTreeMap<String, u32>> = texts.par_iter().map(words).collect();
        let mut all = Self {
            texts: Vec::new(),
            lengths: Vec::new(),
            counts: Vec::new(),
            numbers: HashMap::new(),
            places: Vec::new(),
        };
        for (text, words) in texts.iter().zip(counted) {
            all.add(text.node, words);
        }
        all
    }

    fn add(&mut self, node: u32, words: BTreeMap<String, u32>) {
        let text = self.texts.len() as u32;
        self.texts.push(node);
        self.lengths.push(words.values().map(|count| f64::from(*count)).sum());
        let mut counts = Vec::with_capacity(words.len());
        for (word, count) in words {
            let next = self.places.len() as u32;
            let word = *self.numbers.entry(word).or_insert(next);
            if word == next {
                self.places.push(Vec::new());
            }
            self.places[word as usize].push((text, count));
            counts.push((word, count));
        }
        self.counts.push(counts);
    }

    /// The nodes that are about `question`, and how much, the most first.
    #[must_use]
    pub fn about(&self, question: &str) -> Vec<(u32, f64)> {
        let mut asked = BTreeMap::new();
        count(question, 1, &mut asked);
        let mean = self.lengths.iter().sum::<f64>() / f64::from(self.lengths.len().max(1) as u32);
        let mut scores = vec![0.0; self.texts.len()];
        for word in asked.keys().filter_map(|word| self.numbers.get(word)) {
            let rare = self.rare(*word);
            for (text, count) in &self.places[*word as usize] {
                let (text, count) = (*text as usize, f64::from(*count));
                let long = 1.0 - B + B * self.lengths[text] / mean;
                scores[text] += rare * count * (K + 1.0) / (count + K * long);
            }
        }
        self.ranked(scores)
    }

    /// The nodes that are like `node`, and how much, the most first: 1 has the same words as
    /// often.
    #[must_use]
    pub fn like(&self, node: u32) -> Vec<(u32, f64)> {
        let Some(own) = self.texts.iter().position(|text| *text == node) else { return Vec::new() };
        let weigh = |(word, count): &(u32, u32)| (1.0 + f64::from(*count).ln()) * self.rare(*word);
        let size = |counts: &[(u32, u32)]| counts.iter().map(|it| weigh(it).powi(2)).sum::<f64>();
        let mut scores = vec![0.0; self.texts.len()];
        for word in &self.counts[own] {
            for (text, count) in &self.places[word.0 as usize] {
                scores[*text as usize] += weigh(word) * weigh(&(word.0, *count));
            }
        }
        let size_of_own = size(&self.counts[own]);
        for (text, score) in scores.iter_mut().enumerate().filter(|(_, score)| **score > 0.0) {
            *score /= (size_of_own * size(&self.counts[text])).sqrt();
        }
        scores[own] = 0.0;
        self.ranked(scores)
    }

    /// How much it says that a text has `word`: less, the more have it.
    fn rare(&self, word: u32) -> f64 {
        let (all, with) = (self.texts.len() as u32, self.places[word as usize].len() as u32);
        (1.0 + (f64::from(all - with) + 0.5) / (f64::from(with) + 0.5)).ln()
    }

    fn ranked(&self, scores: Vec<f64>) -> Vec<(u32, f64)> {
        let mut ranked: Vec<(u32, f64)> =
            self.texts.iter().copied().zip(scores).filter(|(_, score)| *score > 0.0).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked
    }
}

/// Adds the words of `text`, each `times`.
fn count(text: &str, times: u32, words: &mut BTreeMap<String, u32>) {
    for word in spoken(text) {
        *words.entry(word).or_default() += times;
    }
}

/// The words of `text`, as they are looked for: a name by its parts, and as a whole.
#[must_use]
pub fn spoken(text: &str) -> Vec<String> {
    let stemmer = Stemmer::create(Algorithm::English);
    let is_part = |letter: char| letter.is_alphanumeric() || letter == '_';
    let mut words = Vec::new();
    for name in text.split(|letter| !is_part(letter)).filter(|name| !name.is_empty()) {
        let parts = word::split(name);
        if parts.len() > 1 {
            words.push(name.to_lowercase());
        }
        words.extend(parts.iter().map(|part| stemmer.stem(part).into_owned()));
    }
    words
}

impl Text {
    /// Its words, those of its name as often as that counts.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        let name = spoken(&self.name);
        let name = (0..NAMED).flat_map(|_| name.iter().cloned());
        name.chain(spoken(&self.text)).collect()
    }
}
