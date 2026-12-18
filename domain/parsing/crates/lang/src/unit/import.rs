//! One thing a file imports.

use super::{Binding, DeclarationId, Numbered};
use crate::{Name, Point};

/// One thing an import names, groups spread.
#[derive(Clone, Debug)]
pub struct Import {
    /// The declaration that imports it.
    pub declaration: DeclarationId,
    /// Where the import starts.
    pub point: Point,
    /// What it imports, as written.
    pub name: Name,
    /// What that makes known, and by which name.
    pub binds: Binding,
    /// Whether it is test code, though what it is in is not.
    pub test: bool,
    /// Whether who imports the file has it too.
    pub passed: bool,
    /// Whether every file of the package has it.
    pub shared: bool,
}

impl Import {
    /// What the name it binds names: what it imports, or the module that starts with.
    #[must_use]
    pub fn bound(&self) -> &Name {
        match &self.binds {
            Binding::Root(root) => root,
            Binding::Name(_) | Binding::Declared | Binding::Everything(_) => &self.name,
        }
    }
}

impl Numbered for Import {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
