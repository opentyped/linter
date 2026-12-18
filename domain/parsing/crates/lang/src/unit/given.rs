//! The name an import gives.

use crate::Path;

/// What an import makes known, and by which name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// What it imports, by this name.
    Name(String),
    /// The module its path starts with, by that name: `import a.b` gives `a`.
    Root(Path),
    /// What it imports, by the name only the imported file says.
    Declared,
    /// Everything in what it imports, by their own names, but these.
    Everything(Vec<String>),
}
