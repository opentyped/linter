//! A run of whole lines of a file.

use tree_sitter::Node;

/// Whole lines of a file, from 1: the first and the last.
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

    /// Those from `node` to the end of `last`: what ends with a line's break ends on that line.
    pub(crate) fn of(node: Node, last: Node) -> Self {
        let first = node.start_position().row as u32 + 1;
        let end = last.end_position();
        let last = if end.column == 0 { end.row } else { end.row + 1 };
        Self { first, last: (last as u32).max(first) }
    }

    /// How many there are.
    #[must_use]
    pub(crate) const fn count(self) -> u32 {
        (self.last + 1).saturating_sub(self.first)
    }

    /// Whether `line` is one of them.
    #[must_use]
    pub(crate) const fn holds(self, line: u32) -> bool {
        self.first <= line && line <= self.last
    }
}
