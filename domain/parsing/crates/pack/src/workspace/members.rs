use crate::Pattern;

/// Which directories a workspace has as packages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members {
    /// Whether the directory it is said in is one.
    pub root: bool,
    /// Those that are, from there, in order: a later one overrules an earlier.
    pub patterns: Vec<Pattern>,
}

impl Members {
    /// Its own directory, and those `patterns` take.
    pub fn of(patterns: impl IntoIterator<Item = Pattern>) -> Self {
        Self { root: true, patterns: patterns.into_iter().collect() }
    }

    /// The same, without its own directory, unless a pattern takes it.
    #[must_use]
    pub fn without_root(self) -> Self {
        Self { root: false, ..self }
    }
}
