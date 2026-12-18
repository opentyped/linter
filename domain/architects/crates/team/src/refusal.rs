use std::{error::Error, fmt};

use relative_path::RelativePathBuf;

use crate::{architect::Name, work::Lack};

/// Why the brief of an architect is refused.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// A subject has no code in it.
    NoCode(RelativePathBuf),
    /// No architect is called so.
    Nobody(Name),
    /// One that comes first does not hold yet, and what it lacks.
    NotYet(Name, Vec<Lack>),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCode(path) => write!(f, "there is no code in `{path}`"),
            Self::Nobody(name) => write!(f, "no architect is called `{name}`"),
            Self::NotYet(name, lacks) => {
                let lacks: Vec<String> = lacks.iter().map(ToString::to_string).collect();
                write!(f, "`{name}` comes first: {}", lacks.join("; "))
            }
        }
    }
}

impl Error for Refusal {}
