//! The packages of a project.

use std::{ops::Deref, slice};

use anyhow::Result;
use relative_path::RelativePath;
use text::starts;

use crate::{
    Pack, Package, Workspaces, inheritance::Ancestry, manifests::ManifestMap,
    membership::Membership, resolution::Resolver,
};

/// The packages of a project, one for each manifest of each family of languages, each filled in
/// with what others say of it.
#[derive(Clone, Debug, Default)]
pub struct Packages(Vec<Package>);

impl Packages {
    /// Resolve each package against the same inherited declarations. A replacement
    /// resolved in one package must not change the choices for the next one.
    pub(crate) fn extend_family(
        &mut self,
        mut manifests: ManifestMap,
        workspaces: &Workspaces,
        pack: &Pack,
    ) -> Result<()> {
        let parents = Ancestry::apply(&mut manifests, workspaces);
        let membership = Membership::of(&manifests, workspaces);
        let resolver = Resolver::new(&manifests, &membership, pack);
        for ((path, manifest), ancestry) in manifests.into_iter().zip(parents) {
            let mut current = manifest.clone();
            resolver.resolve(path, &mut current)?;
            self.0.push(Package::new(&pack.language, path, current, ancestry, &membership));
        }
        Ok(())
    }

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

#[cfg(test)]
mod tests {
    use super::Packages;
    use crate::Package;

    #[test]
    fn a_name_is_of_the_package_with_the_longest_name_it_starts_with() -> anyhow::Result<()> {
        let short = Package::bare("a/b", "packages/short/manifest")?;
        let long = Package::bare("a/b/c", "packages/long/manifest")?;
        // Whichever comes first.
        for all in [[short.clone(), long.clone()], [long, short]] {
            let packages = Packages::from(Vec::from(all));
            let locate = |name| packages.locate(name);
            assert_eq!(locate("a/b/c/base").as_deref(), Some("packages/long/base"));
            assert_eq!(locate("a/b/base").as_deref(), Some("packages/short/base"));
            assert_eq!(locate("a/b/c").as_deref(), Some("packages/long"));
            assert_eq!(locate("a/b").as_deref(), Some("packages/short"));
            // One that only shares letters with a package's name is not in it.
            assert_eq!(locate("a/bc"), None);
            assert_eq!(locate("other/base"), None);
        }
        Ok(())
    }
}
