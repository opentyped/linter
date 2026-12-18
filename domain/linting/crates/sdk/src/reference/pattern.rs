use std::fmt;

use super::Named;

/// Globs of names, as a spec writes them, matched as words are: `*` is any text, `|` either side of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pattern(Vec<String>);

impl Pattern {
    /// Whether it has no glob.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The first of its globs that names `it`.
    #[must_use]
    pub fn find(&self, it: &(impl Named + ?Sized)) -> Option<&str> {
        self.0.iter().map(String::as_str).find(|glob| it.is_named(glob))
    }
}

/// Its globs, as written, joined by ", ".
impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0.join(", "))
    }
}

impl From<Vec<String>> for Pattern {
    fn from(globs: Vec<String>) -> Self {
        Self(globs)
    }
}
