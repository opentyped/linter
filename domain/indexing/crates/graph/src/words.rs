//! The words of code, as it is looked for by them.

use rust_stemmers::{Algorithm, Stemmer};

use crate::Text;

/// How often the name of something counts as said in it.
const NAMED: u32 = 3;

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
