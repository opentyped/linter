//! The packages of a project.

use std::{ops::Deref, slice};

use relative_path::RelativePath;
use text::starts;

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

    /// The path `name` is for, which starts with what code calls a package, the longest of them:
    /// `@org/settings/base.json` is `base.json` in the directory of `@org/settings`.
    pub(crate) fn locate(&self, name: &str) -> Option<String> {
        let named = self.0.iter().filter(|one| starts(name, one.called(), "/"));
        let package = named.max_by_key(|one| one.called().len())?;
        let rest = &name[package.called().len()..];
        Some(RelativePath::new(package.directory()).join_normalized(rest).into_string())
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
