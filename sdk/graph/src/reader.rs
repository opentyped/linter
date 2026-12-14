//! One file being read: its text, and the nodes found in it so far.

use std::{collections::HashMap, ops::Range};

use tree_sitter::Node as Piece;

use crate::{Node, language::Language};

pub(crate) struct Reader<'a> {
    pub(crate) language: &'a Language,
    pub(crate) source: &'a str,
    /// The node each syntax declares, by the syntax's id.
    pub(crate) index: HashMap<usize, u32>,
    pub(crate) nodes: Vec<Node>,
    /// The bytes each node is on, by its id.
    pub(crate) bytes: Vec<Range<usize>>,
}

impl<'a> Reader<'a> {
    pub(crate) fn text(&self, syntax: Piece) -> &'a str {
        &self.source[syntax.byte_range()]
    }

    /// The text of `syntax` on one line.
    pub(crate) fn line(&self, syntax: Piece) -> String {
        self.text(syntax).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// What `call` calls: all of it before its `arguments`. A chain over several lines reads
    /// as one over one: space is kept only between words, as in `new Wallet`.
    pub(crate) fn called(&self, call: Piece, arguments: Option<Piece>) -> String {
        let end = arguments.map_or(call.end_byte(), |arguments| arguments.start_byte());
        let word =
            |letter: Option<char>| letter.is_some_and(|it| it.is_alphanumeric() || it == '_');
        let parts = self.source[call.start_byte()..end].split_whitespace();
        parts.fold(String::new(), |mut text, part| {
            if word(text.chars().next_back()) && word(part.chars().next()) {
                text.push(' ');
            }
            text + part
        })
    }

    /// The innermost node `syntax` declares or is in. By position, for a tree is slow to climb:
    /// each step up starts again from its root.
    pub(crate) fn around(&self, syntax: Piece) -> u32 {
        let bytes = syntax.byte_range();
        // Nodes are in the order they start: the last that starts before it is it, or in
        // something that is.
        let last = self.bytes.partition_point(|node| node.start <= bytes.start).max(1) - 1;
        let mut outer =
            std::iter::successors(Some(last as u32), |node| self.nodes[*node as usize].parent);
        outer.find(|node| bytes.end <= self.bytes[*node as usize].end).unwrap_or(0)
    }

    /// The node an attribute at `syntax` is written on: the one it stands before, or is the
    /// first part of.
    pub(crate) fn after(&self, mut syntax: Piece) -> Option<u32> {
        let declares = |syntax: Piece| self.index.get(&syntax.id()).copied();
        loop {
            let mut next =
                std::iter::successors(syntax.next_named_sibling(), Piece::next_named_sibling);
            let next = next.find(|next| !next.is_extra() && next.kind() != syntax.kind());
            let parent = syntax.parent()?;
            if let Some(node) = next.and_then(declares).or_else(|| declares(parent)) {
                return Some(node);
            }
            if next.is_some() {
                return None;
            }
            syntax = parent;
        }
    }
}
