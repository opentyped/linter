//! A file another names by its path.

use super::{DeclarationId, Numbered};

/// A file named by its path from the directory of the one that names it.
#[derive(Clone, Debug)]
pub struct Include {
    /// The declaration that names it.
    pub declaration: DeclarationId,
    /// The line it is named on.
    pub line: u32,
    /// The path, as written.
    pub path: String,
}

impl Numbered for Include {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
