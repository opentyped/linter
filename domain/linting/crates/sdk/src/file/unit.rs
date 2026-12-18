use std::fmt;

use crate::Path;

/// What a language compiles as one: a file, or, where the files of a directory are one namespace, the
/// directory.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit(Path);

impl Unit {
    /// Where it is.
    #[must_use]
    pub const fn path(&self) -> &Path {
        &self.0
    }
}

/// Its path; `.` for the root.
impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.0.is_root() { f.write_str(".") } else { self.0.fmt(f) }
    }
}

/// As the linter tells it: `.` for the root.
impl From<String> for Unit {
    fn from(text: String) -> Self {
        Self(if text == "." { Path::default() } else { Path::from(text) })
    }
}
