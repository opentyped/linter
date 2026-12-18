//! What a file marks as test code.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::{
    Span,
    language::{Capture, Matches},
};

/// The bytes of what a file marks as test code.
pub(crate) struct Tested(Vec<Span>);

impl Tested {
    /// What `matches` mark: what a test mark is said `@of`, else what it stands before.
    pub(crate) fn of(matches: &Matches) -> Self {
        let not: HashSet<usize> =
            matches.captured(Capture::Not).map(|(_, node)| node.id()).collect();
        let marks = matches
            .captures()
            .filter(|(_, capture, node)| *capture == Capture::Test && !not.contains(&node.id()));
        let marked = marks.filter_map(|(one, _, mark)| one.get(Capture::Of).or_else(|| next(mark)));
        Self(marked.map(|node| node.byte_range().into()).collect())
    }

    /// Whether `node` is in what is marked.
    pub(crate) fn holds(&self, node: Node) -> bool {
        let span: Span = node.byte_range().into();
        self.0.iter().any(|test| test.contains(span))
    }
}

/// What a mark at `node` stands before, other marks of its kind left out.
pub(crate) fn next(node: Node<'_>) -> Option<Node<'_>> {
    let mut next = std::iter::successors(node.next_named_sibling(), Node::next_named_sibling);
    next.find(|next| !next.is_extra() && next.kind() != node.kind())
}
