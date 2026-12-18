//! The words of a text, as the full-text index has them.

use graph::Document;

/// How often the name of a declaration counts as said in its text.
const NAMED: usize = 3;

/// The words of a text, as they are looked for: a name by its parts, and as a whole.
/// `save_wallet` is `save_wallet`, `save` and `wallet`; a question is cut alike.
#[derive(Debug)]
pub(crate) struct Terms(Vec<String>);

impl Terms {
    /// Those of `text`.
    pub(crate) fn of(text: &str) -> Self {
        let mut words = Vec::new();
        for name in text.split(|letter| !word::is_letter(letter)).filter(|name| !name.is_empty()) {
            let parts = word::split(name);
            if parts.len() > 1 {
                words.push(name.to_lowercase());
            }
            words.extend(parts);
        }
        Self(words)
    }
}

impl From<&Document> for Terms {
    /// Those of `document`: of its title as often as a name counts, then of its text.
    fn from(document: &Document) -> Self {
        let title = Self::of(&document.title).0;
        let again = (0..NAMED).flat_map(|_| title.iter().cloned());
        Self(again.chain(Self::of(&document.text).0).collect())
    }
}

impl IntoIterator for Terms {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
