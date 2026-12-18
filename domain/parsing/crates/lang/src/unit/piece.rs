//! One piece of code.

use super::Numbered;
use super::Shape;
use crate::{DeclarationId, Lines};

/// One piece of code inside a declaration.
#[derive(Clone, Debug)]
pub struct Piece {
    /// What it is.
    pub shape: Shape,
    /// The piece around it, by its place among its file's.
    pub parent: Option<u32>,
    /// The declaration it is in.
    pub declaration: DeclarationId,
    /// The lines it is on.
    pub lines: Lines,
    /// Whether an attribute says it: it is of a declaration, and not in its code.
    pub attribute: bool,
    /// What is called, or a literal or comment, as written; nothing of other shapes.
    pub text: String,
}

impl Numbered for Piece {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
