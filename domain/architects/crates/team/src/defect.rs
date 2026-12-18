use std::{error::Error, fmt};

use crate::architect::Name;

/// Why the definition of one architect is refused.
#[derive(Debug)]
pub(crate) enum Defect {
    /// It cannot be read: there is no such file, it is no YAML, or a field of it is unknown or missing.
    Unreadable(anyhow::Error),
    /// It has nothing to do.
    Idle(Name),
    /// A glob of it is none.
    BadGlob(globset::Error),
    /// A skill it names is not there, by its name.
    NoSkill(String, anyhow::Error),
    /// What it says does not fit together, and how.
    Contradiction(Name, Clash),
    /// It changes files and does not say when it is done.
    NotDone(Name),
    /// Another architect of the spec is called so.
    Taken(Name),
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => write!(f, "{error}"),
            Self::Idle(name) => write!(f, "`{name}` has nothing to do"),
            Self::BadGlob(error) => write!(f, "{error}"),
            Self::NoSkill(skill, _) => write!(f, "the skill `{skill}`"),
            Self::Contradiction(name, clash) => write!(f, "`{name}` {clash}"),
            Self::NotDone(name) => {
                write!(f, "`{name}` changes files, and does not say when it is done")
            }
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
            Self::Idle(_) | Self::Contradiction(..) | Self::NotDone(_) | Self::Taken(_) => None,
        }
    }
}

/// How what one architect says does not fit together.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Clash {
    /// It comes after all the others, and after some by name.
    Star,
    /// It sums up what the others said, and changes, reads or says when it is done.
    Summarizer,
    /// It changes nothing, and reads only some files or says when it is done.
    Reviewer,
}

impl fmt::Display for Clash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Star => "comes after all the others, and after some by name",
            Self::Summarizer => {
                "sums up what the others said, and changes, reads or says when it is done"
            }
            Self::Reviewer => "changes nothing, and reads only some files or says when it is done",
        })
    }
}
