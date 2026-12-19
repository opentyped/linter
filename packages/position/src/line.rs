use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// A line of a text, counted from 1: shown, sent and kept as its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Line(u32);

impl Line {
    /// The one after it.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// The one before it; none before the first.
    #[must_use]
    pub fn previous(self) -> Option<Self> {
        (self.0 > 1).then(|| Self(self.0 - 1))
    }

    /// Where it is among the lines of a text, the first being at 0.
    #[must_use]
    pub fn index(self) -> usize {
        self.0.saturating_sub(1) as usize
    }
}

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
