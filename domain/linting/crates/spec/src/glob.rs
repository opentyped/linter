use std::fmt::{self, Display, Formatter};

use globset::{GlobBuilder, GlobMatcher};

use crate::path::Path;

/// A path of the spec as written: `*` is one name and never crosses `/`, `**` any number of them.
#[derive(Clone, Debug)]
pub struct Glob(GlobMatcher);

impl Glob {
    /// `text` as a glob; nothing when it is none.
    #[must_use]
    pub(crate) fn read(text: &str) -> Option<Self> {
        let glob = GlobBuilder::new(text).literal_separator(true).build().ok()?;
        Some(Self(glob.compile_matcher()))
    }

    /// Whether it matches all of `path`.
    #[must_use]
    pub(crate) fn matches(&self, path: &Path) -> bool {
        self.0.is_match(path.as_str())
    }

    /// It as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.glob().glob()
    }
}

impl Display for Glob {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
