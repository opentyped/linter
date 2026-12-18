//! What a use is of.

use super::Declaration;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Something declared here; a file, where it is named as a whole: `import bank`.
    Declaration(Declaration),
    /// A package from outside: `requests`.
    Package(String),
    /// The language's own library: `std`.
    Library(String),
    /// One of several, or unknown: nobody asks which.
    Unresolved,
}
