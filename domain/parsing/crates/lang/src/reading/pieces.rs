//! The code in what a file declares.

use super::{Declarations, Matches, Region};
use crate::{
    Definition, Piece,
    definition::Capture,
    text::{Lines, Text},
    unit::piece::Shape,
};

/// The code of `text` that `matches` capture, in the order it starts, in `declarations`, as
/// `definition` writes it.
pub(crate) fn pieces(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Piece> {
    let attributes = matches.spans(Capture::Attribute);
    let shaped = Region::all(matches, |capture| match capture {
        Capture::Shape(shape) => Some(shape),
        _ => None,
    });
    let piece = |one: &Region<Shape>| Piece {
        shape: one.meaning,
        parent: parent(&shaped, one),
        declaration: declarations.around(one.node),
        lines: Lines::of(one.node, one.last),
        // What an attribute says is said of a declaration, and not by its code.
        attribute: attributes.hold(one.node.byte_range().into()),
        text: said(definition, text, one),
    };
    shaped.iter().map(piece).collect()
}

/// The piece around `one`, of all that are `shaped`. In some languages an `else if` is inside the
/// `else` before it, in others beside it: here, every arm is right under its branch.
fn parent(shaped: &[Region<Shape>], one: &Region<Shape>) -> Option<u32> {
    let mut around = std::iter::successors(one.parent, |at| shaped[*at as usize].parent);
    around.find(|at| one.meaning != Shape::Arm || shaped[*at as usize].meaning != Shape::Arm)
}

/// What a piece says: what a call calls, from where it is written (`\\exec` is `exec`) in the
/// language `definition` defines, or a literal or comment; nothing of other shapes.
fn said(definition: &Definition, text: Text, one: &Region<Shape>) -> String {
    match one.meaning {
        Shape::Call => {
            let called = match one.found.get(Capture::Name) {
                Some(name) => text.called(name, None),
                None => text.called(one.node, one.found.get(Capture::Arguments)),
            };
            definition.modules.unrooted(&called).0.to_owned()
        }
        // Text between tags has what indents it around it.
        Shape::Literal | Shape::Comment => text.text(one.node).trim().to_owned(),
        _ => String::new(),
    }
}
