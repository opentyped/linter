//! The code in what a file declares.

use super::{Declarations, Matches, Region};
use crate::{
    Definition, Piece,
    definition::Capture,
    text::{Text, lines},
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
    let comments = shaped.iter().filter(|one| one.meaning == Shape::Comment);
    let code = text.without_comments(comments.map(|one| one.node));
    let code = Text { text: &code };
    let said = |one: &Region<Shape>| match one.meaning {
        Shape::Call => {
            let called = match one.found.get(Capture::Name) {
                Some(name) => code.called(name, None),
                None => code.called(one.node, one.found.get(Capture::Arguments)),
            };
            definition.modules.unrooted(&called).0.to_owned()
        }
        // Text between tags has what indents it around it.
        Shape::Literal | Shape::Comment => text.text(one.node).trim().to_owned(),
        _ => String::new(),
    };
    let piece = |one: &Region<Shape>| Piece {
        shape: one.meaning,
        parent: parent(&shaped, one),
        declaration: declarations.around(one.node),
        span: (one.node.start_byte()..one.last.end_byte()).into(),
        lines: lines(one.node, one.last),
        // What an attribute says is said of a declaration, and not by its code.
        attribute: attributes.hold(one.node.byte_range().into()),
        text: said(one),
    };
    shaped.iter().map(piece).collect()
}

/// The piece around `one`, of all that are `shaped`. In some languages an `else if` is inside the
/// `else` before it, in others beside it: here, every arm is right under its branch.
fn parent(shaped: &[Region<Shape>], one: &Region<Shape>) -> Option<u32> {
    let mut around = std::iter::successors(one.parent, |at| shaped[*at as usize].parent);
    around.find(|at| one.meaning != Shape::Arm || shaped[*at as usize].meaning != Shape::Arm)
}
