//! The test suite of the code.

use std::collections::HashSet;

use anyhow::Result;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use word::path::{above, parent};

use crate::Languages;

/// The test suite of the code: the files that are test code, as who asks says, and as what runs
/// the tests of each language finds them by itself.
pub struct Suite<'a> {
    /// What who asks says is.
    said: &'a (dyn Fn(&str) -> bool + Sync),
    /// The test globs of the languages.
    globs: GlobSet,
    /// The directories that hold a manifest: the globs are said from there.
    packages: HashSet<String>,
}

impl<'a> Suite<'a> {
    /// That of `files`, as `said` and `languages` say it.
    ///
    /// # Errors
    ///
    /// When a glob of a language is none.
    pub fn find(
        said: &'a (dyn Fn(&str) -> bool + Sync),
        languages: &Languages,
        files: &[String],
    ) -> Result<Self> {
        let glob = |glob: &str| GlobBuilder::new(glob).literal_separator(true).build();
        let mut globs = GlobSetBuilder::new();
        for test in languages.into_iter().flat_map(|language| &language.definition.tests) {
            globs.add(glob(test)?);
        }
        let mut manifests = GlobSetBuilder::new();
        let named = languages.into_iter().filter_map(|one| one.definition.package.as_ref());
        for name in named.filter_map(|package| package.manifest.as_ref()) {
            manifests.add(glob(&format!("**/{name}"))?);
        }
        let manifests = manifests.build()?;
        let packages = files.iter().filter(|path| manifests.is_match(path));
        let packages = packages.map(|path| parent(path).to_owned()).collect();
        Ok(Self { said, globs: globs.build()?, packages })
    }

    /// Whether the file at `path` is test code.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        let package = above(path).find(|directory| self.packages.contains(*directory));
        let own = package.filter(|it| !it.is_empty()).map_or(path, |it| &path[it.len() + 1..]);
        (self.said)(path) || self.globs.is_match(own)
    }
}
