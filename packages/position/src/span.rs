use std::ops::Range;

/// The bytes of a text from `start`, up to `end` and without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first.
    pub start: usize,
    /// The one after the last.
    pub end: usize,
}

impl Span {
    /// All there are.
    pub const ALL: Self = Self { start: 0, end: usize::MAX };

    /// Whether `byte` is one of them.
    #[must_use]
    pub const fn holds(self, byte: usize) -> bool {
        self.start <= byte && byte < self.end
    }
}

impl From<Range<usize>> for Span {
    fn from(bytes: Range<usize>) -> Self {
        Self { start: bytes.start, end: bytes.end }
    }
}
