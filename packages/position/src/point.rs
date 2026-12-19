/// A place in a text: its line, from 1, and its byte, from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    /// The line.
    pub line: u32,
    /// The byte.
    pub byte: usize,
}
