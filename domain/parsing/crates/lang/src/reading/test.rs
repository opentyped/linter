//! A file's test code, known by its test annotations, and what an annotation is written on.

use tree_sitter::Node;

use super::Matches;
use crate::{
    definition::Capture,
    text::{Spans, Text},
};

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

/// The test code of a file, as `matches` annotate it, `declares` telling which syntax is a
/// declaration: what a test annotation is said `@of`, else what it is written on.
pub(crate) fn test_code(matches: &Matches, declares: impl Fn(Node) -> bool + Copy) -> Spans {
    let annotations = matches.said().filter(|(_, capture, _)| *capture == Capture::Test);
    let tested = annotations.filter_map(|(one, _, annotation)| {
        one.get(Capture::Of).or_else(|| written_on(annotation, declares))
    });
    tested.map(|node| node.byte_range().into()).collect()
}

/// The modules right below `text` in files of their own that are test code, by their names, as
/// `matches` capture them; `test_code` is what is test code.
pub(crate) fn test_modules(text: Text, matches: &Matches, test_code: &Spans) -> Vec<String> {
    let modules = matches
        .captured(Capture::TestModule)
        .filter(|(_, name)| test_code.hold(name.byte_range().into()));
    modules.map(|(_, name)| text.flat(name)).collect()
}

/// The named siblings after `node`, but extras: what the grammar puts anywhere, as comments. An
/// annotation or a comment stands before them.
pub(crate) fn siblings(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let all = std::iter::successors(node.next_named_sibling(), Node::next_named_sibling);
    all.filter(|next| !next.is_extra())
}
