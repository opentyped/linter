use crate::Line;

/// A place in a text: its line, from 1, and its byte, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    /// The line.
    pub line: Line,
    /// The byte.
    pub byte: usize,
}
