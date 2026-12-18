use std::fmt;

use crate::{repository::Path, spec::Rule};

/// One thing still missing for an architect's work to hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lack {
    /// A file that is to be there.
    NoFile(Path),
    /// A rule the spec is to check with.
    Unchecked(Rule),
    /// How many problems `check` finds, where it is to find none.
    Found(usize),
    /// The spec, where something is to be judged by it.
    NoSpec,
    /// Why `check` cannot tell.
    Failed(String),
}

impl fmt::Display for Lack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFile(file) => write!(f, "there is no {file}"),
            Self::Unchecked(rule) => write!(f, "nothing is checked with `{rule}`"),
            Self::Found(count) => write!(f, "`check` finds {count}"),
            Self::NoSpec => f.write_str("there is no arch.spec"),
            Self::Failed(why) => f.write_str(why),
        }
    }
}
