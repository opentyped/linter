use std::{error::Error, fmt};

use relative_path::RelativePathBuf;

use crate::architect::{self, Name};

/// Why a team cannot be formed from the files of its architects.
#[derive(Debug)]
pub(crate) enum Flaw {
    /// The definition in a file is refused.
    Invalid(RelativePathBuf, architect::Defect),
    /// One comes after another nobody is called.
    Unknown {
        /// Who comes after.
        who: Name,
        /// The one it comes after, by a name nobody has.
        predecessor: Name,
    },
    /// Some wait for each other: each who waits, and for whom.
    Circle(Vec<(Name, Name)>),
}

impl fmt::Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(path, _) => write!(f, "{path}"),
            Self::Unknown { who, predecessor } => {
                write!(f, "`{who}` comes after `{predecessor}`, and no architect is called so")
            }
            Self::Circle(edges) => {
                for (at, (who, after)) in edges.iter().enumerate() {
                    let before = match at {
                        0 => "",
                        _ if at + 1 == edges.len() => ", and ",
                        _ => ", ",
                    };
                    write!(f, "{before}`{who}` after `{after}`")?;
                }
                Ok(())
            }
        }
    }
}

/// What is wrong in a file, under the file.
impl Error for Flaw {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid(_, defect) => Some(defect),
            Self::Unknown { .. } | Self::Circle(_) => None,
        }
    }
}
