//! Packages that are worked on together, and what they have from that.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::Language;
use word::path::parent;

use crate::bindings::opentyped::packages::manifests;
use crate::{Package, members::Members, package::rooted};

/// What says that packages are worked on together: one of their manifests, or a file of its own.
#[derive(Clone, Debug)]
pub struct Workspace {
    /// The language they are of.
    pub language: Arc<Language>,
    /// The file's path.
    pub path: String,
    /// What it says. Directories are from the root.
    pub says: manifests::Workspace,
    members: Members,
}

impl Workspace {
    /// The one the file at `path` `says`.
    pub(crate) fn new(
        language: &Arc<Language>,
        path: &str,
        mut says: manifests::Workspace,
    ) -> Result<Self> {
        let replaced = says.instead.iter_mut().map(|one| &mut one.by);
        for one in says.offers.iter_mut().map(|one| &mut one.what).chain(replaced) {
            rooted(one, parent(path));
        }
        let members =
            Members::new(parent(path), &says.packages).with_context(|| path.to_owned())?;
        Ok(Self { language: Arc::clone(language), path: path.to_owned(), says, members })
    }

    pub(crate) fn directory(&self) -> &str {
        parent(&self.path)
    }

    /// Which of `packages` it says are its.
    pub(crate) fn packages(&self, packages: &[Package]) -> Vec<usize> {
        let is = |one: &Package| {
            one.speaks(&self.language) && self.members.takes(&one.path, one.directory())
        };
        (0..packages.len()).filter(|at| is(&packages[*at])).collect()
    }
}
