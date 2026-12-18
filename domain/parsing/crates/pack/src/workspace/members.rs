pub use crate::guest::bindings::opentyped::packages::manifests::Members;

use crate::Pattern;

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
