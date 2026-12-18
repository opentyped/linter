//! What is asked of a node of a syntax tree, whatever its text.

use tree_sitter::Node;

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
