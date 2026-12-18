//! The text of a file being read, as its language writes it.

use tree_sitter::Node;

use crate::{Language, Lines};

/// The text of a file, and the language it is written in.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub(crate) language: &'a Language,
    pub(crate) text: &'a str,
}

impl<'a> Source<'a> {
    /// The text of `node`.
    pub(crate) fn text(self, node: Node) -> &'a str {
        &self.text[node.byte_range()]
    }

    /// The text of `node` on one line.
    pub(crate) fn line(self, node: Node) -> String {
        self.text(node).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// `name` without what it is written between.
    pub(crate) fn unmarked(self, name: &str) -> &str {
        let marks = &self.language.definition.syntax.marks;
        name.trim_matches(|it: char| it.is_whitespace() || marks.contains(it))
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

    /// The same, from where it is written: `\\exec` is `exec`.
    pub(crate) fn call(self, call: Node, arguments: Option<Node>) -> String {
        let text = self.called(call, arguments);
        self.language.definition.imports.unrooted(&text).0.to_owned()
    }

    /// Whether nothing but space is before `node` on the line it starts on.
    pub(crate) fn starts_line(self, node: Node) -> bool {
        let before = self.text[..node.start_byte()].rsplit('\n').next();
        before.is_none_or(|before| before.trim().is_empty())
    }

    /// All its lines; one where it has none.
    pub(crate) fn lines(self) -> Lines {
        Lines { first: 1, last: self.text.lines().count().max(1) as u32 }
    }
}

/// The line `node` starts on.
pub(crate) fn row(node: Node) -> u32 {
    node.start_position().row as u32 + 1
}

/// The named siblings after `node`, but extras: what the grammar puts anywhere, as comments.
pub(crate) fn siblings(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let all = std::iter::successors(node.next_named_sibling(), Node::next_named_sibling);
    all.filter(|next| !next.is_extra())
}

/// What a mark at `node` stands before, other marks of its kind left out.
pub(crate) fn marked(node: Node<'_>) -> Option<Node<'_>> {
    siblings(node).find(|next| next.kind() != node.kind())
}
