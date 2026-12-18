//! One path a working tree lists.

use std::fmt::{self, Display, Formatter};

/// One path a working tree lists: a file, or a repository of its own inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A file, by its path.
    File(String),
    /// A repository inside, by the path of its directory.
    Repository(String),
}

impl Entry {
    /// The path of the file it is; none of a repository.
    #[must_use]
    pub fn file(&self) -> Option<&str> {
        match self {
            Self::File(path) => Some(path),
            Self::Repository(_) => None,
        }
    }
}

/// Its path; a repository's ends in `/`: `inner/`.
impl Display for Entry {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::File(path) => f.write_str(path),
            Self::Repository(path) => write!(f, "{path}/"),
        }
    }
}
