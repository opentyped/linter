//! A project, as what its manifests, workspace files and alias files say.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::Result;

use crate::{Listing, Pack, Packages, Workspace, Workspaces, alias, manifests::ManifestMap};

/// A project, as its packs read it: its packages, the workspaces they are in, and the names it has
/// for its own files.
#[derive(Default)]
pub struct Project {
    /// Its packages.
    pub packages: Packages,
    /// What says which of them are worked on together.
    pub workspaces: Workspaces,
    /// The alias files of each family of languages.
    pub aliases: HashMap<String, alias::Files>,
}

impl Project {
    /// What the manifests, workspace files and alias files in `listing` say, read by `packs`.
    /// Languages that share files share their packages: the first pack of each family reads them.
    ///
    /// # Errors
    ///
    /// When one of them cannot be read, or is none.
    pub fn read(listing: Listing, packs: &[Arc<Pack>]) -> Result<Self> {
        let packs = family_readers(packs);
        let mut packages = Packages::default();
        let mut workspaces = Workspaces::default();
        for pack in &packs {
            let manifests = ManifestMap::read(listing, pack)?;
            workspaces.extend(manifests.workspaces()?);
            let files =
                pack.workspace_name().into_iter().flat_map(|name| listing.find_by_name(name));
            for path in files {
                workspaces.extend([Workspace::read(listing, pack, path)?]);
            }
            packages.extend_family(manifests, &workspaces, pack)?;
        }
        let aliases = packs.iter().map(|pack| {
            let family = pack.language.definition.family().to_owned();
            Ok((family, alias::Files::read(listing, pack, |name| packages.locate(name))?))
        });
        let aliases = aliases.collect::<Result<_>>()?;
        Ok(Self { packages, workspaces, aliases })
    }
}

/// The first of `packs` of each family of languages.
fn family_readers(packs: &[Arc<Pack>]) -> Vec<&Pack> {
    let mut families = HashSet::new();
    packs
        .iter()
        .map(Arc::as_ref)
        .filter(|pack| families.insert(pack.language.definition.family()))
        .collect()
}
