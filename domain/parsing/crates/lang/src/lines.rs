//! A run of whole lines of a file.

/// Whole lines of a file, from 1: the first and the last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    /// The first.
    pub first: u32,
    /// The last.
    pub last: u32,
}

impl Lines {
    /// One line.
    #[must_use]
    pub const fn one(line: u32) -> Self {
        Self { first: line, last: line }
    }

    /// Whether `line` is one of them.
    #[must_use]
    pub const fn holds(self, line: u32) -> bool {
        self.first <= line && line <= self.last
    }
}
