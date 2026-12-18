//! Where a name leads.

use crate::Name;

/// What a name is outside the project.
#[derive(Clone, Debug)]
pub struct Origin {
    /// Its name there.
    pub name: Name,
    /// The package it is in, when that is known.
    pub target: Target,
}

/// Where what is named is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// In this file, an index into the project's files.
    File(u32),
    /// All of something that is in these files, as a namespace: which of them, the name does not say.
    Several(Vec<u32>),
    /// In a package from outside the project that its manifest names.
    External(String),
    /// Of what the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known: code that is generated, a mistake.
    Unknown,
}
