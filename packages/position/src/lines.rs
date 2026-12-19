use crate::Line;

/// Whole lines of a text, from 1: the first and the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The first.
    pub first: Line,
    /// The last.
    pub last: Line,
}

impl Lines {
    /// One line.
    #[must_use]
    pub const fn one(line: Line) -> Self {
        Self { first: line, last: line }
    }

    /// How many there are.
    #[must_use]
    pub fn count(self) -> u32 {
        (u32::from(self.last) + 1).saturating_sub(self.first.into())
    }

    /// Whether `line` is one of them.
    #[must_use]
    pub fn holds(self, line: Line) -> bool {
        self.first <= line && line <= self.last
    }
}
