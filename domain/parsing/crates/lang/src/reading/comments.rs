//! The comments of a file, and what each is about.

use position::{Lines, Span, Spans};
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
    let attributes = matches.spans(Capture::Attribute);
    let comment = |(_, node)| {
        let line = point(node).line;
        let written = text.text(node).trim();
        let about = about(text, node, &attributes, declarations);
        Comment {
            line,
            text: written.strip_suffix(closing).unwrap_or(written).to_owned(),
            about: about.unwrap_or_else(|| Lines::one(line)),
        }
    };
    matches.captured(Capture::Shape(Shape::Comment)).map(comment).collect()
}

/// The lines of what `comment` stands before, when it is on a line of its own; `attributes` are
/// those of the file.
fn about(
    text: Text,
    comment: Node,
    attributes: &Spans,
    declarations: &Declarations,
) -> Option<Lines> {
    if !text.starts_line(comment) {
        return None;
    }
    let is_attribute = |node: &Node| {
        let span = Span::from(node.byte_range());
        // What is declared has its attributes inside it in some languages.
        attributes.inside(span) && declarations.around(*node) == declarations.around(comment)
    };
    let next = siblings(comment).find(|next| !is_attribute(next))?;
    Some(lines(comment, next))
}
