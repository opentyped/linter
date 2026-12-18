use crate::{Dependency, Stated, Version};

/// A package taken in place of another wherever that one is needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replacement {
    /// Which version of the package it replaces: every one when unsaid.
    pub version: Stated<Version>,
    /// Whether it is taken only where its own version fits what is needed.
    pub when_fits: bool,
    /// What is taken in its place: the replaced package, from elsewhere or of another version.
    pub by: Dependency,
}

impl Replacement {
    /// `by` in place of every version of its package, whether its own version fits or not.
    #[must_use]
    pub const fn of(by: Dependency) -> Self {
        Self { version: Stated::Unsaid, when_fits: false, by }
    }
}
