use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// A line of a file, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Line(u32);

impl Line {
    /// `line` as a number, 0 for none: as a finding is printed.
    #[must_use]
    pub fn number(line: Option<Self>) -> u32 {
        line.map_or(0, |line| line.0)
    }
}

impl From<u32> for Line {
    fn from(number: u32) -> Self {
        Self(number)
    }
}

/// A line of arch.spec, as the spec counts it.
impl From<usize> for Line {
    fn from(number: usize) -> Self {
        // A spec is read whole, as text: it has fewer lines than `u32` counts.
        Self(number as u32)
    }
}

impl From<Line> for u32 {
    fn from(line: Line) -> Self {
        line.0
    }
}

impl Display for Line {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}
