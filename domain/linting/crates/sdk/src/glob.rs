use std::{fmt, str::FromStr};

use globset::{GlobBuilder, GlobMatcher};

use crate::Path;

/// A pattern of paths, as layers have them: `*` is any part of one name, `**` any number of names.
#[derive(Clone, Debug)]
pub(crate) struct Glob(GlobMatcher);

impl Glob {
    /// Whether it takes `path`.
    #[must_use]
    pub(crate) fn matches(&self, path: &Path) -> bool {
        self.0.is_match(path.text())
    }

    /// The same in every directory, `**/` before it, when it is one in no directory of its own.
    #[must_use]
    pub(crate) fn anywhere(&self) -> Option<Self> {
        let text = self.0.glob().glob();
        if text.contains('/') {
            return None;
        }
        format!("**/{text}").parse().ok()
    }
}

impl fmt::Display for Glob {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0.glob().glob())
    }
}

impl FromStr for Glob {
    /// That it is no path, and why: one sentence of the spec.
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let glob = GlobBuilder::new(text).literal_separator(true).build();
        let glob = glob.map_err(|why| format!("`{text}` is no path: {why}"))?;
        Ok(Self(glob.compile_matcher()))
    }
}
