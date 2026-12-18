//! What a package needs, as a file says it.

mod offer;

pub use offer::Offer;

use crate::{Dependency, Path, contract::opentyped::linter::packages};

/// A file that says what a package needs. A path that is no manifest needs nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    path: Path,
}

impl Manifest {
    /// The file at `path`.
    pub(crate) fn new(path: &Path) -> Self {
        Self { path: path.clone() }
    }

    /// What it says the package needs, itself and not through others: what it inherits is filled in.
    #[must_use]
    pub fn dependencies(&self) -> Vec<Dependency> {
        packages::dependencies(self.path.text()).into_iter().map(Dependency::from).collect()
    }

    /// What it, or a workspace written in it, takes instead of what others, or it itself, ask for.
    #[must_use]
    pub fn replacements(&self) -> Vec<Dependency> {
        packages::replacements(self.path.text()).into_iter().map(Dependency::from).collect()
    }

    /// What the workspaces around it have for it to inherit.
    #[must_use]
    pub fn offers(&self) -> Vec<Offer> {
        packages::offered(self.path.text()).into_iter().map(Offer::from).collect()
    }
}
