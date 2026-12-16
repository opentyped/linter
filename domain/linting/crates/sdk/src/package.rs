//! Packages, as manifests say them.

use crate::bindings::opentyped::linter::packages::{self, Dependency, Offer, Purpose, Source};

/// What a package says of itself.
#[derive(Clone, Copy, Debug)]
pub struct Manifest<'a> {
    pub(crate) path: &'a str,
}

impl Manifest<'_> {
    /// What the package needs: what it inherits is filled in.
    #[must_use]
    pub fn dependencies(self) -> Vec<Dependency> {
        packages::dependencies(self.path)
    }

    /// What it takes instead of what others, or it itself, ask for.
    #[must_use]
    pub fn replacements(self) -> Vec<Dependency> {
        packages::replacements(self.path)
    }

    /// What it may inherit, each with the file that says so.
    #[must_use]
    pub fn offers(self) -> Vec<(String, Offer)> {
        packages::offered(self.path)
    }
}

impl Dependency {
    /// Whether it is taken from where packages are published, by the version that is said.
    #[must_use]
    pub fn is_published(&self) -> bool {
        // What a peer may be is a range, and nothing is taken.
        matches!(self.source, Source::Registry) && self.purpose != Some(Purpose::Peer)
    }
}
