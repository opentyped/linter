use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// A line of a text, counted from 1: shown and sent as its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Line(u32);

impl From<u32> for Line {
    fn from(number: u32) -> Self {
        Self(number)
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
