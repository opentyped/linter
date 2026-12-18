use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::{line::Line, reason::Reason};

/// Why a spec does not read: one reason, at a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    line: Line,
    reason: Reason,
}

impl Refusal {
    /// That of `reason`, at `line`.
    #[must_use]
    pub fn new(line: Line, reason: Reason) -> Self {
        Self { line, reason }
    }

    /// The line it is about.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }

    /// Why.
    #[must_use]
    pub fn reason(&self) -> &Reason {
        &self.reason
    }
}

/// `arch.spec:2: …`.
impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.reason)
    }
}

impl Error for Refusal {}
