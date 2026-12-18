//! The packages of a project.

use std::{ops::Deref, slice};

use crate::Package;

/// The packages of a project, one for each manifest of each family of languages, each filled in
/// with what others say of it.
#[derive(Clone, Debug, Default)]
pub struct Packages(Vec<Package>);

impl Packages {
    /// The one whose manifest is at `path`.
    #[must_use]
    pub fn get_by_path(&self, path: &str) -> Option<&Package> {
        self.0.iter().find(|one| one.path == path)
    }
}

impl From<Vec<Package>> for Packages {
    fn from(all: Vec<Package>) -> Self {
        Self(all)
    }
}

impl Deref for Packages {
    type Target = [Package];

    fn deref(&self) -> &[Package] {
        &self.0
    }
}

impl<'a> IntoIterator for &'a Packages {
    type Item = &'a Package;
    type IntoIter = slice::Iter<'a, Package>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
