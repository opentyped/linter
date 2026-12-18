//! What an import binds.

use crate::Name;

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
