//! A run of bytes of a file's text.

use std::ops::Range;

/// The bytes of a file's text from `start`, up to `end` and without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first.
    pub start: usize,
    /// The one after the last.
    pub end: usize,
}

impl Span {
    /// All there are.
    pub(crate) const ALL: Self = Self { start: 0, end: usize::MAX };

    /// Whether `byte` is one of them.
    #[must_use]
    pub const fn holds(self, byte: usize) -> bool {
        self.start <= byte && byte < self.end
    }

    /// Whether all of `other` is in it.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    /// The same, as the standard library has it.
    pub(crate) const fn range(self) -> Range<usize> {
        self.start..self.end
    }
}

impl From<Range<usize>> for Span {
    fn from(bytes: Range<usize>) -> Self {
        Self { start: bytes.start, end: bytes.end }
    }
}
