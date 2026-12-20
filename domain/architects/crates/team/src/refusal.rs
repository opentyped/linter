use std::{error::Error, fmt};

use itertools::Itertools as _;

use crate::{architect::Name, work::Lack};

/// Why the brief of an architect is refused.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// No architect is called so.
    Nobody(Name),
    /// One that comes first does not hold yet, and what it lacks.
    NotYet(Name, Vec<Lack>),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nobody(name) => write!(f, "no architect is called `{name}`"),
            Self::NotYet(name, lacks) => {
                write!(f, "`{name}` comes first: {}", lacks.iter().join("; "))
            }
        }
    }
}

impl Error for Refusal {}
