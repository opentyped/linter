//! Packages that are worked on together, and what they have from that.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use globset::{GlobBuilder, GlobMatcher};
use lang::Language;
use word::path::{along, parent};

use crate::bindings::opentyped::packages::manifests;
use crate::{Package, package::rooted};

/// What says that packages are worked on together: one of their manifests, or a file of its own.
#[derive(Clone, Debug)]
pub struct Workspace {
    /// The language they are of.
    pub language: Arc<Language>,
    /// The file's path.
    pub path: String,
    /// What it says. Directories are from the root.
    pub says: manifests::Workspace,
}

impl Workspace {
    /// The one the file at `path` `says`.
    pub(crate) fn new(
        language: &Arc<Language>,
        path: &str,
        mut says: manifests::Workspace,
    ) -> Self {
        let replaced = says.instead.iter_mut().map(|one| &mut one.by);
        for one in says.offers.iter_mut().map(|one| &mut one.what).chain(replaced) {
            rooted(one, parent(path));
        }
        Self { language: Arc::clone(language), path: path.to_owned(), says }
    }

    pub(crate) fn directory(&self) -> &str {
        parent(&self.path)
    }

    /// Which of `packages` it says are its.
    pub(crate) fn packages(&self, packages: &[Package]) -> Result<Vec<usize>> {
        let globs = self.says.packages.iter().map(|text| {
            let (is, text) = text.strip_prefix('!').map_or((true, &**text), |text| (false, text));
            let path = along(self.directory(), text);
            let glob = GlobBuilder::new(&path).literal_separator(true).build();
            let glob = glob.with_context(|| self.path.clone())?.compile_matcher();
            Ok((is, path, glob))
        });
        let globs: Vec<(bool, String, GlobMatcher)> = globs.collect::<Result<_>>()?;
        let is = |one: &Package| {
            let mut globs = globs.iter().rev();
            // A manifest is one only by its own path.
            let last =
                globs.find(|(_, path, it)| *path == one.path || it.is_match(one.directory()));
            one.speaks(&self.language) && last.is_some_and(|last| last.0)
        };
        Ok((0..packages.len()).filter(|at| is(&packages[*at])).collect())
    }
}
