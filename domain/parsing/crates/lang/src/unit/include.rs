//! A file another names by its path.

use super::Numbered;

/// A file named by its path from the directory of the one that names it.
#[derive(Clone, Debug)]
pub struct Include {
    /// The declaration that names it, by its number.
    pub declaration: u32,
    /// The line it is named on.
    pub line: u32,
    /// The path, as written.
    pub path: String,
}

impl Numbered for Include {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration + first, ..self }
    }
}
