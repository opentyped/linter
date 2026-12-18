use std::{error::Error, fmt};

use crate::architect::{Contradiction, Name};

/// Why the definition of one architect is refused: of several, the first in this order is given.
#[derive(Debug)]
pub(crate) enum Defect {
    /// It cannot be read: there is no such file, it is no YAML, or a field of it is unknown or missing.
    Unreadable(anyhow::Error),
    /// It changes files, and has no conditions of being done.
    NoConditions(Name),
    /// It has no task: nothing to do.
    NoTask(Name),
    /// A glob of it is none.
    BadGlob(globset::Error),
    /// A skill it names is not there, by its name.
    NoSkill(String, anyhow::Error),
    /// What it says does not fit together, and how.
    Contradiction(Name, Contradiction),
    /// Another architect of the spec is called so.
    Taken(Name),
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => write!(f, "{error}"),
            Self::NoConditions(name) => {
                write!(f, "`{name}` changes files, and does not say when it is done")
            }
            Self::NoTask(name) => write!(f, "`{name}` has nothing to do"),
            Self::BadGlob(error) => write!(f, "{error}"),
            Self::NoSkill(skill, _) => write!(f, "the skill `{skill}`"),
            Self::Contradiction(name, how) => write!(f, "`{name}` {how}"),
            Self::Taken(name) => write!(f, "another architect of the spec is called `{name}`"),
        }
    }
}

/// What went wrong outside, where it did.
impl Error for Defect {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unreadable(error) => error.source(),
            Self::BadGlob(error) => error.source(),
            Self::NoSkill(_, error) => Some(error.as_ref()),
            Self::NoConditions(_) | Self::NoTask(_) | Self::Contradiction(..) | Self::Taken(_) => {
                None
            }
        }
    }
}
