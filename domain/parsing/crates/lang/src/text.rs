//! A file's text, and where a node of its tree is in it.

use position::{Line, Lines, Point};
use tree_sitter::Node;

/// The text of a file.
#[derive(Clone, Copy)]
pub(crate) struct Text<'a> {
    /// The text.
    pub(crate) text: &'a str,
}

impl<'a> Text<'a> {
    /// The text of `node`.
    pub(crate) fn text(self, node: Node) -> &'a str {
        &self.text[node.byte_range()]
    }

    /// The text of `node` on one line.
    pub(crate) fn flat(self, node: Node) -> String {
        text::flat(self.text(node))
    }

    /// What `call` calls: all of it before its `arguments`. A chain over several lines reads
    /// as one over one: space is kept only between words, as in `new Wallet`.
    pub(crate) fn called(self, call: Node, arguments: Option<Node>) -> String {
        let end = arguments.map_or_else(|| call.end_byte(), |arguments| arguments.start_byte());
        let word =
            |letter: Option<char>| letter.is_some_and(|it| it.is_alphanumeric() || it == '_');
        let parts = self.text[call.start_byte()..end].split_whitespace();
        parts.fold(String::new(), |mut text, part| {
            if word(text.chars().next_back()) && word(part.chars().next()) {
                text.push(' ');
            }
            text + part
        })
    }

    /// Whether nothing but space is before `node` on the line it starts on.
    pub(crate) fn starts_line(self, node: Node) -> bool {
        let before = self.text[..node.start_byte()].rsplit('\n').next();
        before.is_none_or(|before| before.trim().is_empty())
    }

    /// All its lines; one where it has none.
    pub(crate) fn lines(self) -> Lines {
        Lines { first: Line::from(1), last: Line::from(self.text.lines().count().max(1) as u32) }
    }
}

/// Where `node` starts.
pub(crate) fn point(node: Node) -> Point {
    Point { line: Line::from(node.start_position().row as u32 + 1), byte: node.start_byte() }
}

/// The lines from `node` to the end of `last`: what ends with a line's break ends on that line.
pub(crate) fn lines(node: Node, last: Node) -> Lines {
    let first = Line::from(node.start_position().row as u32 + 1);
    let end = last.end_position();
    let last = Line::from(if end.column == 0 { end.row } else { end.row + 1 } as u32);
    Lines { first, last: last.max(first) }
}
