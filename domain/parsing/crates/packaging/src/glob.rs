//! Patterns over paths: `packages/*`, `src/**/*.ts`.

use std::str::FromStr;

use globset::{Error, GlobBuilder, GlobMatcher};

/// A pattern over paths from the root: `*` is any text within one directory, `**` any number of
/// directories.
#[derive(Clone, Debug)]
pub(crate) struct Glob(GlobMatcher);

impl Glob {
    pub(crate) fn matches(&self, path: &str) -> bool {
        self.0.is_match(path)
    }

    /// As it is written.
    pub(crate) fn text(&self) -> &str {
        self.0.glob().glob()
    }
}

impl FromStr for Glob {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        Ok(Self(GlobBuilder::new(text).literal_separator(true).build()?.compile_matcher()))
    }
}
