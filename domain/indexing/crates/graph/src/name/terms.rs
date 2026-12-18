//! The words of code, as it is looked for by them.

/// The words of a text, as they are looked for: a name by its parts, and as a whole.
/// `save_wallet` is `save_wallet`, `save` and `wallet`; a question is cut alike.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terms(Vec<String>);

impl Terms {
    /// Those of `text`.
    #[must_use]
    pub fn of(text: &str) -> Self {
        let mut words = Vec::new();
        for name in text.split(|letter| !is_letter(letter)).filter(|name| !name.is_empty()) {
            let parts = word::split(name);
            if parts.len() > 1 {
                words.push(name.to_lowercase());
            }
            words.extend(parts);
        }
        Self(words)
    }

    /// These `times` over, then `more`.
    #[must_use]
    pub fn repeated(self, times: usize, more: Self) -> Self {
        let again = (0..times).flat_map(|_| self.0.iter().cloned());
        Self(again.chain(more.0).collect())
    }
}

impl IntoIterator for Terms {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// Whether `letter` may be in a name.
pub(crate) fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}
