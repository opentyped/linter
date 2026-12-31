//! Open English `WordNet` noun and verb senses. The first lookup builds the shared index.
use std::{
    collections::{BTreeMap, BTreeSet},
    io::BufReader,
    sync::LazyLock,
};

use anyhow::{Context as _, Result, anyhow, ensure};
use flate2::bufread::GzDecoder;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// SHA-256 of the uncompressed Open English `WordNet` 2026 XML release.
pub const VERSION: &str = "5bfe5b59cff17119d2ae585ff4b2c0a443fd4aadcfe398cd3114e007077eb742";

const ENDINGS: [(&str, &str); 7] =
    [("ies", "y"), ("s", ""), ("es", ""), ("ed", ""), ("ed", "e"), ("ing", ""), ("ing", "e")];

/// Case and whitespace carry no identity. Keep all domain qualifiers.
#[must_use]
pub fn norm(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// One lexical meaning. Equal labels can identify different meanings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Sense {
    /// `WordNet` synset including part of speech.
    pub id: String,
    /// Lemma shown on the path.
    pub label: String,
}

/// One possible meaning of a term, with the evidence needed to distinguish it from others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    /// Synset ID including its part of speech.
    pub id: String,
    /// Lemmas in source order.
    pub words: Vec<String>,
    /// Definition of this meaning.
    pub gloss: String,
    /// All root-to-sense paths, shortest first.
    pub paths: Vec<Vec<Sense>>,
}

/// Look up a term and its common English inflections, once per sense in ID order.
/// The caller decides whether an unmatched phrase warrants a separate lookup of its final word.
///
/// # Errors
/// The part of speech is neither `n` nor `v`, or the bundled vocabulary is invalid.
pub fn candidates(word: &str, pos: &str) -> Result<Vec<Candidate>> {
    ensure!(matches!(pos, "n" | "v"), "expected n or v, got {pos:?}");
    let lexicon = Lexicon::bundled()?;
    let word = norm(word);
    let rows = lexicon.matches(&word, pos);
    Ok(rows.into_iter().map(|row| lexicon.candidate(row, &word)).collect())
}

/// Possible readings, with the matched noun when only a broader meaning is available.
pub struct Lookup {
    /// For example, "price" for the qualified term "limit price".
    pub broader: Option<String>,
    /// Alternatives to review. The vocabulary never selects a reading.
    pub choices: Vec<Candidate>,
}

impl Lookup {
    /// Prefer the full term. Only an unmatched compound noun can fall back to its head.
    ///
    /// # Errors
    /// Invalid part of speech or vocabulary.
    pub fn find(term: &str, pos: &str) -> Result<Self> {
        let word = norm(term);
        let mut choices = candidates(&word, pos)?;
        let mut broader = None;
        if pos == "n"
            && choices.is_empty()
            && let Some((_, noun)) = word.rsplit_once(' ')
        {
            choices = candidates(noun, pos)?;
            if !choices.is_empty() {
                broader = Some(noun.to_owned());
            }
        }
        Ok(Self { broader, choices })
    }
}

/// Reconstruct all ancestry paths with the chosen leaf label. Ties retain parent order.
///
/// # Errors
/// The sense ID is unknown or the bundled vocabulary is invalid.
pub fn paths(id: &str, label: &str) -> Result<Vec<Vec<Sense>>> {
    let lexicon = Lexicon::bundled()?;
    Ok(lexicon.ancestry(lexicon.row(id)?, label))
}

/// One possible grouping of selected meanings, independent of the displayed ancestry path.
#[derive(Debug, Serialize)]
pub struct Ancestor {
    /// Synset ID including part of speech.
    pub id: String,
    /// The same label used for this ancestor in candidate paths.
    pub label: String,
    /// Definition of this meaning.
    pub gloss: String,
    /// A vocabulary root or an immediate child of the noun root.
    pub generic: bool,
}

/// Find the most specific senses covering every selected ID, in ID order.
/// A selection can itself cover the others. Fewer than two selections or
/// disjoint ancestries yield no suggestions.
///
/// # Errors
/// An unknown sense ID or an invalid bundled vocabulary.
pub fn ancestors(ids: &[&str]) -> Result<Vec<Ancestor>> {
    let lexicon = Lexicon::bundled()?;
    let rows = ids.iter().map(|id| lexicon.row(id)).collect::<Result<Vec<_>>>()?;
    if rows.len() < 2 {
        return Ok(Vec::new());
    }
    let mut common = lexicon.lineage(rows[0]);
    for &row in &rows[1..] {
        let lineage = lexicon.lineage(row);
        common.retain(|i| lineage.contains(i));
    }
    Ok(lexicon.nearest(common))
}

// Rows are sorted by ID. Both parent links and the spelling index refer to row numbers.
#[derive(Deserialize)]
struct Synset {
    id: Box<str>,
    words: Box<[Box<str>]>,
    parents: Box<[usize]>,
    gloss: Box<str>,
}

impl Synset {
    fn validate(&self) -> Result<()> {
        let id = &self.id;
        let (digits, pos) = id.split_once('-').with_context(|| format!("invalid sense {id}"))?;
        ensure!(matches!(pos, "n" | "v"), "invalid part of speech for {id}");
        ensure!(digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_digit()), "bad ID {id}");
        ensure!(
            !self.words.is_empty() && self.words.iter().all(|w| !w.trim().is_empty()),
            "missing lemma for {id}"
        );
        Ok(())
    }

    fn label(&self, word: &str) -> &str {
        self.words
            .iter()
            .find(|lemma| norm(lemma) == word)
            .or_else(|| {
                self.words.iter().find(|lemma| word.ends_with(&format!(" {}", norm(lemma))))
            })
            .unwrap_or(&self.words[0])
    }

    fn ancestor(&self) -> &str {
        match self.id.as_ref() {
            "09786620-n" => "doer",
            "00772482-v" => "cause",
            _ => &self.words[0],
        }
    }
}

struct Lexicon {
    senses: Box<[Synset]>,
    lemmas: BTreeMap<Box<str>, Vec<usize>>,
}

#[derive(Clone, Copy)]
enum Visit {
    Unseen,
    Active,
    Complete,
}

impl Lexicon {
    fn bundled() -> Result<&'static Self> {
        static LEXICON: LazyLock<Result<Lexicon>> = LazyLock::new(|| {
            let gzip = include_bytes!("../../../vocabulary/wordnet.gz");
            let rows = BufReader::new(GzDecoder::new(gzip.as_slice()));
            Lexicon::index(serde_json::from_reader(rows)?)
        });
        LEXICON.as_ref().map_err(|error| anyhow!("{error:#}"))
    }

    fn index(senses: Box<[Synset]>) -> Result<Self> {
        ensure!(senses.len() == 85_702, "incomplete WordNet vocabulary");
        ensure!(senses.is_sorted_by(|a, b| a.id < b.id), "duplicate or unordered sense IDs");
        let mut visits = vec![Visit::Unseen; senses.len()];
        let mut lemmas = BTreeMap::<Box<str>, Vec<usize>>::new();
        for (row, sense) in senses.iter().enumerate() {
            Self::check(&senses, row, &mut visits)?;
            for word in &sense.words {
                let key = norm(word).into_boxed_str();
                lemmas.entry(key).or_insert_with(|| Vec::with_capacity(1)).push(row);
            }
        }
        Ok(Self { senses, lemmas })
    }

    fn check(senses: &[Synset], row: usize, visits: &mut [Visit]) -> Result<()> {
        let sense = &senses[row];
        match visits[row] {
            Visit::Complete => return Ok(()),
            Visit::Active => anyhow::bail!("cycle at {}", sense.id),
            Visit::Unseen => visits[row] = Visit::Active,
        }
        sense.validate()?;
        for &parent in &sense.parents {
            let broader =
                senses.get(parent).with_context(|| format!("missing parent of {}", sense.id))?;
            ensure!(
                broader.id.bytes().last() == sense.id.bytes().last(),
                "incompatible parent {} of {}",
                broader.id,
                sense.id
            );
            Self::check(senses, parent, visits)?;
        }
        visits[row] = Visit::Complete;
        Ok(())
    }

    fn row(&self, id: &str) -> Result<usize> {
        self.senses
            .binary_search_by(|sense| sense.id.as_ref().cmp(id))
            .map_err(|_insertion| anyhow!("unknown WordNet sense {id}"))
    }

    fn lineage(&self, row: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![row];
        while let Some(i) = pending.pop() {
            if seen.insert(i) {
                pending.extend_from_slice(&self.senses[i].parents);
            }
        }
        seen
    }

    // Every ancestor of a common sense is also common. Removing direct parents
    // therefore removes every broader match, even on a longer alternative path.
    fn nearest(&self, common: BTreeSet<usize>) -> Vec<Ancestor> {
        let mut nearest = common.clone();
        for row in common {
            for parent in &self.senses[row].parents {
                nearest.remove(parent);
            }
        }
        nearest.into_iter().map(|row| self.ancestor(row)).collect()
    }

    fn ancestor(&self, row: usize) -> Ancestor {
        let sense = &self.senses[row];
        let generic = sense.parents.is_empty()
            || (sense.id.ends_with("-n")
                && sense.parents.iter().any(|&p| self.senses[p].parents.is_empty()));
        Ancestor {
            id: sense.id.to_string(),
            label: sense.ancestor().to_owned(),
            gloss: sense.gloss.to_string(),
            generic,
        }
    }

    fn matches(&self, word: &str, pos: &str) -> BTreeSet<usize> {
        let inflections = ENDINGS.iter().filter_map(|&(suffix, ending)| {
            let stem = word.strip_suffix(suffix)?;
            self.lemmas.get(format!("{stem}{ending}").as_str())
        });
        self.lemmas
            .get(word)
            .into_iter()
            .chain(inflections)
            .flatten()
            .copied()
            .filter(|&i| self.senses[i].id.ends_with(pos))
            .collect()
    }

    fn candidate(&self, row: usize, word: &str) -> Candidate {
        let sense = &self.senses[row];
        Candidate {
            id: sense.id.to_string(),
            words: sense.words.iter().map(ToString::to_string).collect(),
            gloss: sense.gloss.to_string(),
            paths: self.ancestry(row, sense.label(word)),
        }
    }

    fn ancestry(&self, row: usize, label: &str) -> Vec<Vec<Sense>> {
        let mut paths = Vec::new();
        self.walk(row, label, &mut Vec::new(), &mut paths);
        paths.sort_by_key(Vec::len);
        paths
    }

    fn walk<'a>(
        &'a self,
        row: usize,
        label: &'a str,
        trail: &mut Vec<(&'a str, &'a str)>,
        paths: &mut Vec<Vec<Sense>>,
    ) {
        let sense = &self.senses[row];
        trail.push((&sense.id, label));
        if sense.parents.is_empty() {
            paths.push(
                trail
                    .iter()
                    .rev()
                    .map(|&(id, label)| Sense { id: id.into(), label: label.into() })
                    .collect(),
            );
        }
        for &parent in &sense.parents {
            self.walk(parent, self.senses[parent].ancestor(), trail, paths);
        }
        trail.pop();
    }
}
