use std::{cell::RefCell, collections::HashMap};

use crate::bindings::opentyped::{
    linter::packages::{self, Package},
    packages::manifests::{Dependency, Offer},
};

/// What manifests say.
#[derive(Debug, Default)]
pub struct Packages {
    /// What was asked of files already: it is asked of few, and often.
    known: RefCell<HashMap<String, Option<Package>>>,
}

impl Packages {
    /// The package `path` is in, when a manifest above it says.
    #[must_use]
    pub fn of(&self, path: &str) -> Option<Package> {
        let packages = &mut self.known.borrow_mut();
        if let Some(known) = packages.get(path) {
            return known.clone();
        }
        packages.entry(path.to_owned()).or_insert_with(|| packages::packaged(path)).clone()
    }

    /// What the manifest at `path` says it needs, what it inherits filled in.
    #[must_use]
    pub fn dependencies(&self, path: &str) -> Vec<Dependency> {
        packages::dependencies(path)
    }

    /// What the manifest at `path` takes instead of what others, or it itself, ask for.
    #[must_use]
    pub fn replacements(&self, path: &str) -> Vec<Dependency> {
        packages::replacements(path)
    }

    /// What the workspaces that the package of the manifest at `path` is in have for it to
    /// inherit, each with the file that says so.
    #[must_use]
    pub fn offered(&self, path: &str) -> Vec<(String, Offer)> {
        packages::offered(path)
    }
}
