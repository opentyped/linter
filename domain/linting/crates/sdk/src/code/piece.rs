use crate::{
    Line,
    bindings::opentyped::linter::code::{self, Shape},
    declaration::Id,
};

/// A piece of code inside a declaration: the same tree for the same code in every language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// What it is.
    pub shape: Shape,
    /// What is called, or the literal or the comment, as written; nothing for the other shapes.
    pub text: String,
    /// The declaration it is in.
    pub declaration: Id,
    /// Its first line.
    pub line: Line,
    /// Its last line.
    pub last: Line,
    /// Whether an attribute says it: it is of a declaration, and not in its code.
    pub attribute: bool,
    /// The piece it is in, by where that is among its file's.
    parent: Option<usize>,
}

impl Piece {
    /// Where the piece it is in is among its file's.
    pub(crate) const fn parent(&self) -> Option<usize> {
        self.parent
    }
}

impl From<code::Piece> for Piece {
    fn from(piece: code::Piece) -> Self {
        let code::Piece { shape, parent, node, line, last, attribute, text } = piece;
        Self {
            shape,
            text,
            declaration: Id::from(node),
            line: Line::from(line),
            last: Line::from(last),
            attribute,
            parent: parent.map(|at| at as usize),
        }
    }
}
