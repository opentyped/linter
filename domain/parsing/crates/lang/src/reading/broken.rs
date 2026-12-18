//! Where a file did not parse.

use std::collections::HashSet;

use tree_sitter::{Node, Tree};

use super::Matches;
use crate::{definition::Capture, text::Point};

/// The line of the first part of `tree` that did not parse, the innermost; where all did, of the
/// first syntax `matches` say the grammar took for what it is not.
pub(crate) fn broken(tree: &Tree, matches: &Matches) -> Option<u32> {
    // What a pattern knows by a `@_name` is no mistake of the grammar.
    let known = matches.captures().filter(|(_, capture, _)| *capture == Capture::Own);
    let known: HashSet<usize> = known.map(|(.., node)| node.id()).collect();
    let misread = matches
        .captures()
        .filter(|(_, capture, node)| *capture == Capture::Broken && !known.contains(&node.id()));
    let misread = || misread.map(|(.., node)| Point::from(node).line).min();
    first_error(tree.root_node()).or_else(misread)
}

/// The line of the first thing in `node` that did not parse.
fn first_error(node: Node) -> Option<u32> {
    if !node.has_error() {
        return None;
    }
    let mut cursor = node.walk();
    let inside = node.children(&mut cursor).find_map(first_error);
    inside.or_else(|| Some(Point::from(node).line))
}
