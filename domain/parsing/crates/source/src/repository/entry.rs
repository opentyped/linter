//! One path a working tree lists.

use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

/// One path a working tree lists: a file, or a repository of its own inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A file, by its path.
    File(String),
    /// A repository inside, by the path of its directory.
    Repository(String),
}

impl Entry {
    /// What Git calls `path`, by its path from `directory`, when it is there and `below` the top as
    /// `directory` is. A name that is not UTF-8 is in no spec.
    pub(super) fn listed(directory: &Path, below: &Path, path: &[u8]) -> Option<Self> {
        let path = Path::new(str::from_utf8(path).ok()?).strip_prefix(below).ok()?;
        let path = path.to_str()?.trim_end_matches('/');
        // What is tracked may be gone. Git lists all file by file, but for a repository inside this one.
        let is_inner = directory.join(path).symlink_metadata().ok()?.is_dir();
        let path = path.to_owned();
        Some(if is_inner { Self::Repository(path) } else { Self::File(path) })
    }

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
