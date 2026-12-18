//! Packages that are worked on together, and what they have from that.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::Language;
use word::path::parent;

use crate::pack::opentyped::packages::manifests;
use crate::{Pack, Project, contract, members::Members};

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
    /// What the workspace file at `path` says, `pack` reading it.
    pub(crate) fn read(project: Project, pack: &Pack, path: &str) -> Result<Self> {
        let says = pack.workspace(&project.text(path)?).with_context(|| path.to_owned());
        let mut says = says?;
        contract::root_workspace(&mut says, parent(path));
        Self::new(&pack.language, path, says)
    }

    /// The one the file at `path` `says`, its paths from the root.
    pub(crate) fn new(
        language: &Arc<Language>,
        path: &str,
        says: manifests::Workspace,
    ) -> Result<Self> {
        let members =
            Members::new(parent(path), &says.packages).with_context(|| path.to_owned())?;
        Ok(Self { language: Arc::clone(language), path: path.to_owned(), says, members })
    }

    pub(crate) fn directory(&self) -> &str {
        parent(&self.path)
    }

    /// Whether its globs take the package whose manifest is at `path`.
    pub(crate) fn takes(&self, path: &str) -> bool {
        self.members.takes(path, parent(path))
    }
}
