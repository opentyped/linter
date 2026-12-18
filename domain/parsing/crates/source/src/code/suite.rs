//! The test suite of the code.

use std::collections::HashSet;

use anyhow::Result;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use relative_path::RelativePath;

use crate::Languages;

/// The test suite of the code: the files that are test code, as who asks says, and as what runs
/// the tests of each language finds them by itself.
pub struct Suite<'a> {
    /// What who asks names as test code.
    named: &'a (dyn Fn(&str) -> bool + Sync),
    /// The test globs of the languages.
    globs: GlobSet,
    /// The directories that hold a manifest: the globs are said from there.
    packages: HashSet<String>,
}

impl<'a> Suite<'a> {
    /// That of `files`, as who asks `named` it, and as `languages` say it.
    ///
    /// # Errors
    ///
    /// When a glob of a language is none.
    pub fn of(
        named: &'a (dyn Fn(&str) -> bool + Sync),
        languages: &Languages,
        files: &[String],
    ) -> Result<Self> {
        let glob = |glob: &str| GlobBuilder::new(glob).literal_separator(true).build();
        let mut globs = GlobSetBuilder::new();
        for test in languages.into_iter().flat_map(|language| &language.definition.tests) {
            globs.add(glob(test)?);
        }
        let mut manifests = GlobSetBuilder::new();
        let packaging = languages.into_iter().filter_map(|one| one.definition.package.as_ref());
        for file in packaging.filter_map(|packaging| packaging.manifest.as_ref()) {
            manifests.add(glob(&format!("**/{file}"))?);
        }
        let manifests = manifests.build()?;
        let packages = files.iter().filter(|path| manifests.is_match(path));
        let packages = packages
            .map(|path| {
                RelativePath::new(path).parent().map_or("", RelativePath::as_str).to_owned()
            })
            .collect();
        Ok(Self { named, globs: globs.build()?, packages })
    }

    /// Whether the file at `path` is test code.
    #[must_use]
    pub fn contains(&self, path: &str) -> bool {
        let mut above = RelativePath::new(path).ancestors().skip(1).map(RelativePath::as_str);
        let package = above.find(|directory| self.packages.contains(*directory));
        let own = package.map_or(path, |it| path[it.len()..].trim_start_matches('/'));
        (self.named)(path) || self.globs.is_match(own)
    }
}
