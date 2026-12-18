use std::fmt;

use relative_path::RelativePathBuf;
use spec::Name;

/// One thing still missing for an architect's work to hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lack {
    /// What is to be at a path: a file or a directory.
    NoPath(RelativePathBuf),
    /// A rule the spec is to check with.
    Unchecked(Name),
    /// The problems `check` finds, where it is to find none: how many.
    Problems(usize),
    /// The spec, where something is to be judged by it.
    NoSpec,
    /// The error for which `check` cannot tell, as it says it.
    Error(String),
}

impl fmt::Display for Lack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath(missing) => write!(f, "there is no {missing}"),
            Self::Unchecked(rule) => write!(f, "nothing is checked with `{rule}`"),
            Self::Problems(count) => write!(f, "`check` finds {count}"),
            Self::NoSpec => f.write_str("there is no arch.spec"),
            Self::Error(why) => f.write_str(why),
        }
    }
}
