//! Answers to what may not be known.

use crate::{Fit, Linking};

/// The answer to a question of yes or no, which may not be known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Yes,
    No,
    Unknown,
}

impl Answer {
    /// Whether both are so: no when either is not, else not known when either is not known.
    pub(crate) const fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Yes, Self::Yes) => Self::Yes,
            _ => Self::Unknown,
        }
    }
}

impl From<Fit> for Answer {
    fn from(fit: Fit) -> Self {
        match fit {
            Fit::Yes => Self::Yes,
            Fit::No => Self::No,
            Fit::Unknown => Self::Unknown,
        }
    }
}

impl From<Linking> for Answer {
    fn from(linking: Linking) -> Self {
        match linking {
            Linking::WhenFits => Self::Yes,
            Linking::Never => Self::No,
            Linking::Unknown => Self::Unknown,
        }
    }
}

impl From<Answer> for Option<bool> {
    fn from(answer: Answer) -> Self {
        match answer {
            Answer::Yes => Some(true),
            Answer::No => Some(false),
            Answer::Unknown => None,
        }
    }
}
