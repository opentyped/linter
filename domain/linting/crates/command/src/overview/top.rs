use std::fmt::{self, Display, Formatter};

/// Where a file is at the top of the repository: in a directory there, or in the root itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Top {
    /// In the root itself.
    Root,
    /// In the directory of this name.
    Directory(String),
}

impl From<&str> for Top {
    /// Where the file at `path`, from the root, is.
    fn from(path: &str) -> Self {
        path.split_once('/').map_or(Self::Root, |(top, _)| Self::Directory(top.to_owned()))
    }
}

/// `arch`, or `the root itself`.
impl Display for Top {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Root => f.write_str("the root itself"),
            Self::Directory(name) => f.write_str(name),
        }
    }
}
