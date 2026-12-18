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
    pub(crate) fn new(line: Line, reason: Reason) -> Self {
        Self { line, reason }
    }
}

/// `arch.spec:2: …`.
impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.reason)
    }
}

impl Error for Refusal {}
