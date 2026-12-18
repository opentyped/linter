//! What an annotation is written on, and the syntax it, or a comment, stands before.

use tree_sitter::Node;

/// What `annotation` is written on, `declares` telling which syntax is a declaration: the
/// declaration it stands before, other annotations of its kind left out, or is the first part of;
/// else the other syntax it stands before. Where nothing follows it in what holds it, what that is
/// written on.
pub(crate) fn written_on(
    annotation: Node<'_>,
    declares: impl Fn(Node) -> bool,
) -> Option<Node<'_>> {
    let mut node = annotation;
    loop {
        let next = siblings(node).find(|next| next.kind() != node.kind());
        let parent = node.parent()?;
        match next {
            Some(next) if declares(next) => return Some(next),
            _ if declares(parent) => return Some(parent),
            Some(next) => return Some(next),
            None => node = parent,
        }
    }
}

/// The named siblings after `node`, but extras: what the grammar puts anywhere, as comments. An
/// annotation or a comment stands before them.
pub(crate) fn siblings(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let all = std::iter::successors(node.next_named_sibling(), Node::next_named_sibling);
    all.filter(|next| !next.is_extra())
}
