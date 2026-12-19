use position::Line;

/// The lines something is written on: the first, and the last.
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
    pub(crate) fn holds(self, other: Self) -> bool {
        self.first <= other.first && other.last <= self.last
    }
}

impl From<Span> for (u32, u32) {
    fn from(span: Span) -> Self {
        (span.first.into(), span.last.into())
    }
}
