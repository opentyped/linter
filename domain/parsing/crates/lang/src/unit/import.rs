//! One thing a file imports.

use super::{DeclarationId, Given, Numbered};
use crate::{Path, Point};

/// One thing an import names, groups spread.
#[derive(Clone, Debug)]
pub struct Import {
    /// The declaration that imports it.
    pub declaration: DeclarationId,
    /// Where the import starts.
    pub point: Point,
    /// What it imports, as written.
    pub path: Path,
    /// What that makes known, and by which name.
    pub gives: Given,
    /// Whether it is test code, though what it is in is not.
    pub test: bool,
    /// Whether who imports the file has it too.
    pub passed: bool,
    /// Whether every file of the package has it.
    pub shared: bool,
}

impl Import {
    /// The name it gives, where it gives one of its own.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match &self.gives {
            Given::Name(name) => Some(name),
            Given::Root(path) => Some(&path.text),
            Given::Declared | Given::Everything(_) => None,
        }
    }

    /// What the name it gives names: what it imports, or the module that starts with.
    #[must_use]
    pub fn bound(&self) -> &Path {
        match &self.gives {
            Given::Root(path) => path,
            Given::Name(_) | Given::Declared | Given::Everything(_) => &self.path,
        }
    }

    /// What it leaves out of everything it imports.
    #[must_use]
    pub fn but(&self) -> &[String] {
        match &self.gives {
            Given::Everything(but) => but,
            Given::Name(_) | Given::Root(_) | Given::Declared => &[],
        }
    }
}

impl Numbered for Import {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
