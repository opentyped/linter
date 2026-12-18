//! One file being read: its text, and the nodes found in it so far.

use std::{collections::HashMap, ops::Range};

use tree_sitter::Node as Piece;

use crate::{Declaration, Language};

/// The text of a file, as its language writes it.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub(crate) language: &'a Language,
    pub(crate) all: &'a str,
}

impl<'a> Source<'a> {
    pub(crate) fn text(&self, syntax: Piece) -> &'a str {
        &self.all[syntax.byte_range()]
    }

    /// `name` without what it is written between.
    pub(crate) fn unmarked<'t>(&self, name: &'t str) -> &'t str {
        let marks = &self.language.definition.query.marks;
        name.trim_matches(|it: char| it.is_whitespace() || marks.contains(it))
    }

    /// The text of `syntax` on one line.
    pub(crate) fn line(&self, syntax: Piece) -> String {
        self.text(syntax).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// What `call` calls: all of it before its `arguments`. A chain over several lines reads
    /// as one over one: space is kept only between words, as in `new Wallet`.
    pub(crate) fn called(&self, call: Piece, arguments: Option<Piece>) -> String {
        let end = arguments.map_or_else(|| call.end_byte(), |arguments| arguments.start_byte());
        let word =
            |letter: Option<char>| letter.is_some_and(|it| it.is_alphanumeric() || it == '_');
        let parts = self.all[call.start_byte()..end].split_whitespace();
        parts.fold(String::new(), |mut text, part| {
            if word(text.chars().next_back()) && word(part.chars().next()) {
                text.push(' ');
            }
            text + part
        })
    }

    /// The same, from where it is written: `\\exec` is `exec`.
    pub(crate) fn call(&self, call: Piece, arguments: Option<Piece>) -> String {
        let text = self.called(call, arguments);
        self.language.definition.imports.unrooted(&text).0.to_owned()
    }
}

/// What was found in a file so far.
pub(crate) struct Reader<'a> {
    pub(crate) source: Source<'a>,
    /// The node each syntax declares, by the syntax's id.
    pub(crate) index: HashMap<usize, u32>,
    pub(crate) nodes: Vec<Declaration>,
    /// The bytes each node is on, by its id.
    pub(crate) bytes: Vec<Range<usize>>,
    /// The bytes of what is marked as test code.
    pub(crate) tested: Vec<Range<usize>>,
}

impl Reader<'_> {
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

    /// Whether `syntax` is in something marked as test code.
    pub(crate) fn is_tested(&self, syntax: Piece) -> bool {
        let bytes = syntax.byte_range();
        self.tested.iter().any(|test| test.start <= bytes.start && bytes.end <= test.end)
    }

    /// What an attribute at `syntax` stands before, other attributes left out.
    pub(crate) fn next(syntax: Piece<'_>) -> Option<Piece<'_>> {
        let mut next =
            std::iter::successors(syntax.next_named_sibling(), Piece::next_named_sibling);
        next.find(|next| !next.is_extra() && next.kind() != syntax.kind())
    }

    /// The node an attribute at `syntax` is written on: the one it stands before, or is the
    /// first part of.
    pub(crate) fn after(&self, mut syntax: Piece) -> Option<u32> {
        let declares = |syntax: Piece| self.index.get(&syntax.id()).copied();
        loop {
            let next = Self::next(syntax);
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
