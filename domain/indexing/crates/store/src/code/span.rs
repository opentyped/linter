//! The lines something is written on.

use super::Line;

/// The first of them, and the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first.
    pub first: Line,
    /// The last.
    pub last: Line,
}

impl Span {
    /// Whether `other` is on these lines.
    #[must_use]
    pub fn around(self, other: Self) -> bool {
        self.first <= other.first && other.last <= self.last
    }
}

impl From<Span> for (u32, u32) {
    fn from(span: Span) -> Self {
        (span.first.into(), span.last.into())
    }
}
