//! What a name is outside the project, where a file of it only passes it on.

use super::Name;

/// What a name is outside the project, where a file of it only passes it on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// Its name there.
    pub name: Name,
    /// Where it is from.
    pub outside: Outside,
}

/// Where outside the project something is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outside {
    /// A package from outside the project that its manifest names.
    External(String),
    /// What the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known.
    Unknown,
}
