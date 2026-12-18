use crate::bindings::opentyped::linter::packages;

/// What versions of a package a dependency asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    /// None here: what it inherits from may say.
    Unsaid,
    /// It depends on something that is not here.
    Unknown,
    /// As written: `^1.2`.
    Written(String),
}

impl From<packages::Version> for Version {
    fn from(version: packages::Version) -> Self {
        match version {
            packages::Version::Unsaid => Self::Unsaid,
            packages::Version::Unknown => Self::Unknown,
            packages::Version::Is(text) => Self::Written(text),
        }
    }
}
