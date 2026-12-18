use crate::Line;

/// The lines something is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first.
    pub first: Line,
    /// How many there are, test code inside it aside.
    pub lines: u32,
}
