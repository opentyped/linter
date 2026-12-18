use std::{error::Error, fmt};

use crate::{Defect, Lack, Name, Path};

/// Why a question has no answer.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The definition in a file is refused.
    Invalid(Path, Defect),
    /// One comes after another nobody is called.
    Unknown {
        /// Who comes after.
        who: Name,
        /// The name nobody has.
        after: Name,
    },
    /// Some wait for each other: each who waits, and for whom.
    Circle(Vec<(Name, Name)>),
    /// A subject has no code in it.
    NoCode(Path),
    /// No architect is called so.
    Nobody(Name),
    /// One that comes first does not hold yet, and what it lacks.
    NotYet(Name, Vec<Lack>),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(path, _) => write!(f, "{path}"),
            Self::Unknown { who, after } => {
                write!(f, "`{who}` comes after `{after}`, and no architect is called so")
            }
            Self::Circle(edges) => {
                let edges: Vec<String> =
                    edges.iter().map(|(a, b)| format!("`{a}` after `{b}`")).collect();
                match edges.split_last() {
                    Some((last, [])) => f.write_str(last),
                    Some((last, rest)) => write!(f, "{}, and {last}", rest.join(", ")),
                    None => Ok(()),
                }
            }
            Self::NoCode(path) => write!(f, "there is no code in `{path}`"),
            Self::Nobody(name) => write!(f, "no architect is called `{name}`"),
            Self::NotYet(name, lacks) => {
                let lacks: Vec<String> = lacks.iter().map(ToString::to_string).collect();
                write!(f, "`{name}` comes first: {}", lacks.join("; "))
            }
        }
    }
}

/// What is wrong in a file, under the file.
impl Error for Refusal {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid(_, defect) => Some(defect),
            _ => None,
        }
    }
}
