//! The code in what a file declares.

use tree_sitter::Node;

use super::{Declarations, Matches, Region, Text};
use crate::{Lines, Piece, Shape, Span, language::Capture};

/// The code of `text` that `matches` capture, in the order it starts, in `declarations`.
pub(crate) fn pieces(text: Text, matches: &Matches, declarations: &Declarations) -> Vec<Piece> {
    let attributes = matches.captured(Capture::Attribute).map(|(_, node)| node.byte_range());
    let mut attributes: Vec<Span> = attributes.map(Span::from).collect();
    attributes.sort_by_key(|bytes| bytes.start);
    let shaped = Region::all(matches, |capture| match capture {
        Capture::Shape(shape) => Some(shape),
        _ => None,
    });
    let piece = |one: &Region<Shape>| Piece {
        shape: one.meaning,
        parent: parent(&shaped, one),
        declaration: declarations.around(one.node),
        lines: Lines::of(one.node, one.last),
        attribute: within(&attributes, one.node),
        text: said(text, one),
    };
    shaped.iter().map(piece).collect()
}

/// The piece around `one`, of all that are `shaped`. In some languages an `else if` is inside the
/// `else` before it, in others beside it: here, every arm is right under its branch.
fn parent(shaped: &[Region<Shape>], one: &Region<Shape>) -> Option<u32> {
    let mut around = std::iter::successors(one.parent, |at| shaped[*at as usize].parent);
    around.find(|at| one.meaning != Shape::Arm || shaped[*at as usize].meaning != Shape::Arm)
}

/// What a piece says: what a call calls, from where it is written (`\\exec` is `exec`), or a
/// literal or comment; nothing of other shapes.
fn said(text: Text, one: &Region<Shape>) -> String {
    match one.meaning {
        Shape::Call => {
            let called = match one.found.get(Capture::Name) {
                Some(name) => text.called(name, None),
                None => text.called(one.node, one.found.get(Capture::Arguments)),
            };
            text.language.definition.imports.unrooted(&called).0.to_owned()
        }
        // Text between tags has what indents it around it.
        Shape::Literal | Shape::Comment => text.text(one.node).trim().to_owned(),
        _ => String::new(),
    }
}

/// Whether `node` is in one of `attributes`: what an attribute says is said of a declaration,
/// and not by its code.
fn within(attributes: &[Span], node: Node) -> bool {
    let before = attributes.partition_point(|bytes| bytes.start <= node.start_byte());
    before.checked_sub(1).is_some_and(|at| node.end_byte() <= attributes[at].end)
}
