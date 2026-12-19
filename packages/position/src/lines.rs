/// Whole lines of a text, from 1: the first and the last.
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

    /// How many there are.
    #[must_use]
    pub const fn count(self) -> u32 {
        (self.last + 1).saturating_sub(self.first)
    }

    /// Whether `line` is one of them.
    #[must_use]
    pub const fn holds(self, line: u32) -> bool {
        self.first <= line && line <= self.last
    }
}
