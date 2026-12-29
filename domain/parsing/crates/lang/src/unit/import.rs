//! One thing a file imports, and what that binds.

use super::{Location, Name, Renumber};

use crate::DeclarationId;

/// One thing an import names, groups spread.
#[derive(Clone, Debug)]
pub struct Import {
    /// The declaration that imports it.
    pub declaration: DeclarationId,
    /// Where the import and its selection are written.
    pub source: ImportSource,
    /// What it imports, as written.
    pub name: Name,
    /// What that makes known, and by which name.
    pub binds: Binding,
    /// Whether it is test code: in what a test annotation is written on.
    pub test: bool,
    /// Whether who imports the file has it too.
    pub passed: bool,
    /// The module whose descendants can use this import. Empty means the declaring module.
    pub scope: Option<String>,
    /// Whether every file of the package has it.
    pub shared: bool,
    /// Which names the import can introduce.
    pub items: Items,
}

/// All selections from one path share its position in lookup order.
#[derive(Clone, Copy, Debug)]
pub struct ImportSource {
    /// The captured import path, before expanding groups.
    pub path: Location,
    /// The selected name before aliasing, or the path when no name is selected.
    pub selected: Location,
}

/// Names selected by an import, independent of its aliases or wildcard syntax.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Items {
    /// An ordinary import.
    Names,
    /// Static members of the named type.
    StaticMembers,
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

impl Renumber for Import {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}

/// What an import makes known, and by which name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// What it imports, by this name.
    Name(String),
    /// The module its name starts with, by that name: `import a.b` gives `a`.
    Root(Name),
    /// What it imports, by the name only the imported file says.
    Declared,
    /// Everything in what it imports, by their own names, but these.
    Everything(Vec<String>),
}

impl Binding {
    /// The name it gives, where it gives one of its own.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Name(name) => Some(name),
            Self::Root(root) => Some(&root.text),
            Self::Declared | Self::Everything(_) => None,
        }
    }

    /// What it leaves out of everything it imports.
    #[must_use]
    pub fn but(&self) -> &[String] {
        match self {
            Self::Everything(but) => but,
            Self::Name(_) | Self::Root(_) | Self::Declared => &[],
        }
    }
}
