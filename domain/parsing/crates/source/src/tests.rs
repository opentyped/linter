//! Which files are tests where nobody says so: those that what runs tests finds by itself.

use std::{collections::HashSet, sync::Arc};

use anyhow::Result;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use lang::Language;
use word::path::{above, parent};

/// Those of a codebase.
pub(crate) struct Tests {
    globs: GlobSet,
    /// The directories that have a manifest.
    packages: HashSet<String>,
}

impl Tests {
    /// Those among `files`, as `languages` say it.
    pub(crate) fn of(languages: &[Arc<Language>], files: &[String]) -> Result<Self> {
        let mut globs = GlobSetBuilder::new();
        for glob in languages.iter().flat_map(|language| &language.definition.tests) {
            globs.add(GlobBuilder::new(glob).literal_separator(true).build()?);
        }
        let mut manifests = GlobSetBuilder::new();
        let named =
            languages.iter().filter_map(|one| one.definition.package.as_ref()?.manifest.as_ref());
        for name in named {
            manifests.add(GlobBuilder::new(&format!("**/{name}")).literal_separator(true).build()?);
        }
        let manifests = manifests.build()?;
        let packages = files.iter().filter(|path| manifests.is_match(path));
        Ok(Self {
            globs: globs.build()?,
            packages: packages.map(|path| parent(path).to_owned()).collect(),
        })
    }

    /// Whether the file at `path` is one.
    pub(crate) fn has(&self, path: &str) -> bool {
        let package = above(path).find(|directory| self.packages.contains(*directory));
        let own = package.filter(|it| !it.is_empty()).map_or(path, |it| &path[it.len() + 1..]);
        self.globs.is_match(own)
    }
}
