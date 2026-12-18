use crate::Line;

/// The lines something is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first.
    pub first: Line,
    /// How many there are, test code inside it aside.
    pub lines: u32,
}

impl Span {
    /// The last of them, as they are counted.
    #[must_use]
    pub fn last(self) -> Line {
        Line::from((u32::from(self.first) + self.lines).saturating_sub(1))
    }
}
