//! A file another names by its path.

use super::Renumber;
use position::Point;

use crate::DeclarationId;

/// A file named by its path from the directory of the one that names it.
#[derive(Clone, Debug)]
pub struct Include {
    /// The declaration that names it.
    pub declaration: DeclarationId,
    /// Where it is named.
    pub point: Point,
    /// The path, as written.
    pub path: String,
}

impl Renumber for Include {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
