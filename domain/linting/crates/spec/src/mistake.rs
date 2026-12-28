use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::line::Line;

/// What is wrong in the text of a spec, said where it was found, at a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    line: Line,
    message: String,
}

impl Mistake {
    /// That `message` is wrong at `line`.
    pub(crate) fn new(line: Line, message: impl Display) -> Self {
        Self { line, message: message.to_string() }
    }
}

/// `stopslop.spec:2: …`.
impl Display for Mistake {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.line, self.message)
    }
}

impl Error for Mistake {}
