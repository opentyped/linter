use std::fmt::{self, Display, Formatter};

/// The directory at the top of the repository that a file is in: the root itself, or one in it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Directory {
    /// The root itself.
    Root,
    /// The top directory of this name.
    Top(String),
}

impl From<&str> for Directory {
    /// That of the file at `path`, from the root.
    fn from(path: &str) -> Self {
        path.split_once('/').map_or(Self::Root, |(top, _)| Self::Top(top.to_owned()))
    }
}

/// `arch`, or `the root itself`.
impl Display for Directory {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Root => f.write_str("the root itself"),
            Self::Top(name) => f.write_str(name),
        }
    }
}
