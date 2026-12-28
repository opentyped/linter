//! The comments of a file, and what each is about.

use std::{cell::LazyCell, collections::HashSet};

use position::Lines;
use tree_sitter::Node;

use super::{Declarations, Matches, siblings};
use crate::{
    Definition,
    definition::Capture,
    text::{Text, lines, point},
    unit::{Comment, piece::Shape},
};

/// The comments of `text`, as `matches` capture them, in `declarations`; `definition` says how a
/// comment closes. A comment beside code is about its line, one on a line of its own about the
/// declaration or statement after it.
pub(crate) fn comments(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Comment> {
    let closing = definition.query.closing.as_deref().unwrap_or_default();
    let attributes = matches.captured(Capture::Attribute).map(|(_, node)| node.id()).collect();
    let comments: Vec<_> = matches.captured(Capture::Shape(Shape::Comment)).collect();
    let mut result = Vec::with_capacity(comments.len());
    // Follow each query's adjacent `@of` links once. Only the last comment needs
    // to find the statement, which can be inside a following statement list.
    for run in comments.chunk_by(|(found, _), (_, next)| found.get(Capture::Of) == Some(*next)) {
        let target = LazyCell::new(|| {
            let &(found, last) = run.last()?;
            found.get(Capture::Of).or_else(|| following(last, &attributes, declarations))
        });
        for &(_, node) in run {
            let line = point(node).line;
            let written = text.text(node).trim();
            let about = if text.starts_line(node)
                && let Some(last) = *target
            {
                lines(node, last)
            } else {
                Lines::one(line)
            };
            result.push(Comment {
                line,
                text: written.strip_suffix(closing).unwrap_or(written).to_owned(),
                about,
            });
        }
    }
    result
}

/// The next sibling after `comment`, skipping attributes of the following declaration.
fn following<'t>(
    comment: Node<'t>,
    attributes: &HashSet<usize>,
    declarations: &Declarations,
) -> Option<Node<'t>> {
    let is_attribute = |node: &Node| {
        // A statement containing an annotated declaration is still a statement.
        let wrapper = node.named_child_count() == 1
            && node.named_child(0).is_some_and(|child| attributes.contains(&child.id()));
        (attributes.contains(&node.id()) || wrapper)
            && declarations.around(*node) == declarations.around(comment)
    };
    siblings(comment).find(|next| !is_attribute(next))
}
