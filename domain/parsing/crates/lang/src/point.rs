//! A place in a file's text.

use tree_sitter::Node;

/// A place in a file's text: its line, from 1, and its byte, from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    /// The line.
    pub line: u32,
    /// The byte.
    pub byte: usize,
}

impl From<Node<'_>> for Point {
    /// Where `node` starts.
    fn from(node: Node) -> Self {
        Self { line: node.start_position().row as u32 + 1, byte: node.start_byte() }
    }
}
