//! The code in what a file declares.

use std::ops::Range;

use tree_sitter::Node;

use super::{Declarations, Nested, Source};
use crate::{
    Lines, Piece, Shape,
    language::{Capture, Matches},
};

/// The code of `source` that `matches` capture, in the order it starts, in `declarations`.
pub(crate) fn pieces(source: Source, matches: &Matches, declarations: &Declarations) -> Vec<Piece> {
    let mut attributes = matches.spans(Capture::Attribute);
    attributes.sort_by_key(|bytes| bytes.start);
    let shaped = Nested::all(matches, |capture| match capture {
        Capture::Shape(shape) => Some(shape),
        _ => None,
    });
    let piece = |one: &Nested<Shape>| Piece {
        shape: one.meaning,
        parent: parent(&shaped, one),
        declaration: declarations.around(one.node),
        lines: Lines::of(one.node, one.last),
        attribute: within(&attributes, one.node),
        text: text(source, one),
    };
    shaped.iter().map(piece).collect()
}

/// The piece around `one`, of all that are `shaped`. In some languages an `else if` is inside the
/// `else` before it, in others beside it: here, every arm is right under its branch.
fn parent(shaped: &[Nested<Shape>], one: &Nested<Shape>) -> Option<u32> {
    let mut around = std::iter::successors(one.parent, |at| shaped[*at as usize].parent);
    around.find(|at| one.meaning != Shape::Arm || shaped[*at as usize].meaning != Shape::Arm)
}

/// What a piece says: what a call calls, or a literal or comment; nothing of other shapes.
fn text(source: Source, one: &Nested<Shape>) -> String {
    match one.meaning {
        Shape::Call => one
            .name
            .map_or_else(|| source.call(one.node, one.arguments), |name| source.call(name, None)),
        // Text between tags has what indents it around it.
        Shape::Literal | Shape::Comment => source.text(one.node).trim().to_owned(),
        _ => String::new(),
    }
}

/// Whether `node` is in one of `attributes`: what an attribute says is said of a declaration,
/// and not by its code.
fn within(attributes: &[Range<usize>], node: Node) -> bool {
    let before = attributes.partition_point(|bytes| bytes.start <= node.start_byte());
    before.checked_sub(1).is_some_and(|at| node.end_byte() <= attributes[at].end)
}
