//! Packages that are worked on together, and what they have from that.

mod members;
mod offers;

use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::Language;
use relative_path::RelativePath;

use crate::pack::contract;
use crate::{Linking, Offers, Pack, Reach, Replacement, Tree};
use members::Members;

/// What says that packages are worked on together: one of their manifests, or a file of its own.
/// Paths are from the root.
#[derive(Clone, Debug)]
pub struct Workspace {
    /// The language they are of.
    pub language: Arc<Language>,
    /// The file's path.
    pub path: String,
    /// The packages it has.
    members: Members,
    /// When it takes a member for what another member needs.
    pub(crate) linking: Linking,
    /// What its members may inherit.
    pub offers: Offers,
    /// What is taken instead, for every member.
    pub replacements: Vec<Replacement>,
    /// Whom what a member replaces is for.
    pub(crate) reach: Reach,
}

impl Workspace {
    /// What the workspace file at `path` says, `pack` reading it.
    pub(crate) fn read(tree: Tree, pack: &Pack, path: &str) -> Result<Self> {
        let said = pack.workspace(&tree.text(path)?).with_context(|| path.to_owned())?;
        Self::new(&pack.language, path, said)
    }

    /// The one the file at `path` says is `said`, which writes its paths from its directory.
    pub(crate) fn new(
        language: &Arc<Language>,
        path: &str,
        said: contract::manifests::Workspace,
    ) -> Result<Self> {
        let contract::manifests::Workspace {
            members,
            linking,
            mut offers,
            mut replacements,
            reach,
        } = said;
        let directory = RelativePath::new(path).parent().map_or("", RelativePath::as_str);
        let members = Members::new(directory, &members).with_context(|| path.to_owned())?;
        let replaced = replacements.iter_mut().map(|one| &mut one.by);
        for one in offers.iter_mut().map(|one| &mut one.dependency).chain(replaced) {
            one.root(directory);
        }
        let (language, path) = (Arc::clone(language), path.to_owned());
        Ok(Self { language, path, members, linking, offers, replacements, reach })
    }

    pub(crate) fn directory(&self) -> &str {
        RelativePath::new(&self.path).parent().map_or("", RelativePath::as_str)
    }

    /// Whether its globs take the package whose manifest is at `path`.
    pub(crate) fn takes(&self, path: &str) -> bool {
        self.members.takes(path, RelativePath::new(path).parent().map_or("", RelativePath::as_str))
    }
}
