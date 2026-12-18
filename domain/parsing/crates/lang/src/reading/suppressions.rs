//! The comments of a file that let findings off.

use std::ops::Range;

use tree_sitter::Node;

use super::{Declarations, Source, row};
use crate::{
    Lines, Shape, Suppression,
    language::{Capture, Matches},
};

/// What the comments of `source` let off, as `matches` capture them, in `declarations`. A comment
/// beside code is about its line, one on a line of its own about the declaration or statement
/// after it.
pub(crate) fn suppressions(
    source: Source,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Suppression> {
    let closing = source.language.definition.query.closing.as_deref().unwrap_or_default();
    let comments = matches.captured(Capture::Shape(Shape::Comment));
    let read = |(_, comment)| {
        let lines = || {
            about(source, comment, matches, declarations)
                .unwrap_or_else(|| Lines::one(row(comment)))
        };
        Suppression::read(source.text(comment), closing, row(comment), lines)
    };
    comments.filter_map(read).collect()
}

/// The lines of what `comment` stands before, when it is on a line of its own.
fn about(
    source: Source,
    comment: Node,
    matches: &Matches,
    declarations: &Declarations,
) -> Option<Lines> {
    let before = &source.text[..comment.start_byte()];
    let beside = before.rsplit('\n').next().is_some_and(|line| !line.trim().is_empty());
    if beside {
        return None;
    }
    let attributes = matches.spans(Capture::Attribute);
    let is_attribute = |node: &Node| {
        let bytes = node.byte_range();
        let within = |it: &Range<usize>| bytes.start <= it.start && it.end <= bytes.end;
        // What is declared has its attributes inside it in some languages.
        attributes.iter().any(within) && declarations.around(*node) == declarations.around(comment)
    };
    let mut next = std::iter::successors(comment.next_named_sibling(), Node::next_named_sibling);
    let next = next.find(|next| !next.is_extra() && !is_attribute(next))?;
    Some(Lines { first: row(comment), last: next.end_position().row as u32 + 1 })
}
