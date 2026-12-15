//! Code by the words in it: what is about a question, and what is like something.
//!
//! Every line is of one declaration, the innermost it is in, with the comment right above it. How
//! alike two texts are is a ranking and no fact: it is shown, and nothing is judged by it.

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    ops::Range,
    path::Path,
};

use anyhow::{Context as _, Result};
use lang::{Kind, Node, Shape, Span};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use rust_stemmers::{Algorithm, Stemmer};

use crate::{File, Graph};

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
    /// Those of the code of `graph`, which is under `root`; not of tests.
    ///
    /// # Errors
    ///
    /// When a file cannot be read.
    pub fn of(graph: &Graph, root: &Path) -> Result<Self> {
        let files: Vec<&File> =
            graph.files.iter().filter(|file| !file.test && !file.nodes.is_empty()).collect();
        let read = |file: &&File| -> Result<Vec<(u32, BTreeMap<String, u32>)>> {
            let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
            Ok(texts(graph, file, &String::from_utf8_lossy(&text)))
        };
        let read: Vec<_> = files.par_iter().map(read).collect();
        let mut all = Self {
            texts: Vec::new(),
            lengths: Vec::new(),
            counts: Vec::new(),
            numbers: HashMap::new(),
            places: Vec::new(),
        };
        for texts in read {
            for (node, words) in texts? {
                all.add(node, words);
            }
        }
        Ok(all)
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

/// What has a text of its own: a file, and what is declared in it but not in a function.
fn has_text(nodes: &[Node], first: u32, node: &Node) -> bool {
    let part = matches!(node.kind, Kind::Field | Kind::EnumMember | Kind::Variable);
    let within = |parent: u32| {
        matches!(nodes[(parent - first) as usize].kind, Kind::Function | Kind::Method)
    };
    !node.test && !part && !node.parent.is_some_and(within)
}

/// The words of each declaration of `file`, which says `text`.
fn texts(graph: &Graph, file: &File, text: &str) -> Vec<(u32, BTreeMap<String, u32>)> {
    let nodes = graph.nodes_of(file);
    let lines: Vec<&str> = text.lines().collect();
    let first = file.nodes.start;
    let own: Vec<&Node> = nodes.iter().filter(|node| has_text(nodes, first, node)).collect();
    // Those inside others come after them: the last that takes a line has it.
    let mut of: Vec<Option<usize>> = vec![None; lines.len()];
    let mut is_above = vec![false; lines.len()];
    for piece in file.syntax.iter().filter(|it| it.attribute || it.shape == Shape::Comment) {
        is_above[range(piece.span, lines.len())].fill(true);
    }
    for (at, node) in own.iter().enumerate() {
        let Range { start, end } = range(node.span, lines.len());
        let above = is_above[..start].iter().rev().take_while(|is| **is).count();
        of[start - above..end].fill(Some(at));
    }
    for node in nodes.iter().filter(|node| node.test) {
        of[range(node.span, lines.len())].fill(None);
    }
    let mut words: Vec<BTreeMap<String, u32>> = vec![BTreeMap::new(); own.len()];
    for (line, of) in lines.iter().zip(of) {
        if let Some(of) = of {
            count(line, 1, &mut words[of]);
        }
    }
    for (node, words) in own.iter().zip(&mut words) {
        count(&file.path, 1, words);
        count(&node.name, NAMED, words);
        if let Some(around) = node.parent.map(|parent| &nodes[(parent - first) as usize]) {
            count(&around.name, 1, words);
        }
    }
    own.iter().map(|node| node.id).zip(words).collect()
}

/// Where the lines of `span` are among `all` of them.
fn range(span: Span, all: usize) -> Range<usize> {
    let end = (span.last as usize).min(all);
    (span.first.max(1) as usize - 1).min(end)..end
}

/// Adds the words of `text`, each `times`: a name by its parts, and as a whole.
fn count(text: &str, times: u32, words: &mut BTreeMap<String, u32>) {
    let stemmer = Stemmer::create(Algorithm::English);
    let is_part = |letter: char| letter.is_alphanumeric() || letter == '_';
    for name in text.split(|letter| !is_part(letter)).filter(|name| !name.is_empty()) {
        let parts = word::split(name);
        if parts.len() > 1 {
            *words.entry(name.to_lowercase()).or_default() += times;
        }
        for part in parts {
            *words.entry(stemmer.stem(&part).into_owned()).or_default() += times;
        }
    }
}
