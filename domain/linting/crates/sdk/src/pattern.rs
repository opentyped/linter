//! Globs of words, as the spec writes them, and what they are matched against.

pub(crate) mod glob;
mod subject;

use std::fmt;

pub use subject::Subject;

/// Globs of words, as a spec writes them: `*` is any text, `|` either side of it. What `filter::Glob` is of
/// paths, it is of names, packages and calls.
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
    pub fn find(&self, it: &(impl Subject + ?Sized)) -> Option<&str> {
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
