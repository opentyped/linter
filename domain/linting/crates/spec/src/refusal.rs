use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::line::Line;

/// Why a spec does not read: what is wrong, said where it was found, at a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    line: Line,
    message: String,
}

impl Refusal {
    /// That `message` is wrong at `line`.
    pub(crate) fn new(line: Line, message: impl Display) -> Self {
        Self { line, message: message.to_string() }
    }
}

/// `arch.spec:2: …`.
impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.message)
    }
}

impl Error for Refusal {}
