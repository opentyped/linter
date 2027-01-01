//! A file's text, and where a node of its tree is in it.

use std::borrow::Cow;

use position::{Line, Lines, Point, Span};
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

    /// Blank grammar trivia for name lookup, keeping every original byte offset.
    /// A literal treated as documentation by the query is still a literal.
    pub(crate) fn without_comments<'t>(
        self,
        comments: impl Iterator<Item = Node<'t>>,
    ) -> Cow<'a, str> {
        let mut code = Cow::Borrowed(self.text);
        for node in comments.filter(Node::is_extra) {
            let bytes = node.byte_range();
            let spaces = " ".repeat(bytes.len());
            code.to_mut().replace_range(bytes, &spaces);
        }
        code
    }

    /// What `call` calls: all of it before its `arguments`. A chain over several lines reads
    /// as one over one: space is kept only between words, as in `new Wallet`.
    pub(crate) fn called(self, call: Node, arguments: Option<Node>) -> String {
        let end = arguments.map_or_else(|| call.end_byte(), callee_end).max(call.start_byte());
        let word = |letter: Option<char>| letter.is_some_and(text::is_letter);
        let parts = self.text[call.start_byte()..end].split_whitespace();
        parts.fold(String::new(), |mut text, part| {
            if word(text.chars().next_back()) && word(part.chars().next()) {
                text.push(' ');
            }
            text + part
        })
    }

    /// Original byte span before the argument boundary, without trailing whitespace.
    pub(crate) fn callee_span(self, bytes: Span, boundary: usize) -> Option<Span> {
        if !bytes.holds(boundary) {
            return None;
        }
        let start = bytes.start;
        let end = start + self.text[start..boundary].trim_end().len();
        (start < end).then_some(Span { start, end })
    }

    /// Whether nothing but space is before `node` on the line it starts on.
    pub(crate) fn starts_line(self, node: Node) -> bool {
        let before = &self.text[..node.start_byte()];
        let before = before.strip_prefix('\u{feff}').unwrap_or(before);
        before.rsplit('\n').next().is_none_or(|line| line.trim().is_empty())
    }

    /// Some grammars include the line break in a comment.
    pub(crate) fn ends_line(self, node: Node) -> bool {
        let after = &self.text[node.end_byte()..];
        node.end_position().column == 0
            || after.split('\n').next().is_none_or(|line| line.trim().is_empty())
    }

    /// All its lines; one where it has none.
    pub(crate) fn lines(self) -> Lines {
        Lines { first: Line::from(1), last: Line::from(self.text.lines().count().max(1) as u32) }
    }
}

/// Comments between the callee and its arguments belong to neither.
pub(crate) fn callee_end(arguments: Node) -> usize {
    let mut boundary = arguments;
    while let Some(previous) = boundary.prev_sibling() {
        if !previous.is_extra() {
            return previous.end_byte();
        }
        boundary = previous;
    }
    boundary.start_byte()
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
