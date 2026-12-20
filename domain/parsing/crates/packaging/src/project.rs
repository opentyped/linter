//! A project, as what its manifests, workspace files and alias files say.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::Result;

use crate::contract;
use crate::{
    Listing, Pack, Package, Packages, Workspace, Workspaces, alias, inheritance::Ancestry,
    manifests::ManifestMap, membership::Membership, resolution,
};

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
        let packs = firsts(packs);
        let (mut all, mut workspaces) = (Vec::new(), Workspaces::default());
        for pack in &packs {
            let manifests = ManifestMap::read(listing, pack)?;
            workspaces.extend(manifests.workspaces()?);
            let files =
                pack.workspace_name().into_iter().flat_map(|name| listing.find_by_name(name));
            for path in files {
                workspaces.extend([Workspace::read(listing, pack, path)?]);
            }
            all.extend(packages(&manifests, &workspaces, pack)?);
        }
        let packages = Packages::from(all);
        let aliases = packs.iter().map(|pack| {
            let family = pack.language.definition.family().to_owned();
            Ok((family, alias::Files::read(listing, pack, |name| packages.locate(name))?))
        });
        let aliases = aliases.collect::<Result<_>>()?;
        Ok(Self { packages, workspaces, aliases })
    }
}

/// The first of `packs` of each family of languages.
fn firsts(packs: &[Arc<Pack>]) -> Vec<&Arc<Pack>> {
    let mut families = HashSet::new();
    let first = |one: &&Arc<Pack>| families.insert(one.language.definition.family().to_owned());
    packs.iter().filter(first).collect()
}

/// The packages `manifests` are, with what they inherit from `workspaces` and are members of,
/// and where what each takes is taken from, `pack` telling which versions fit.
fn packages(manifests: &ManifestMap, workspaces: &Workspaces, pack: &Pack) -> Result<Vec<Package>> {
    // Where a manifest's parents are does not change with what it inherits: it is walked again.
    let ancestry = |path: &str| Ancestry::of(path, manifests, workspaces);
    let inherited = manifests.map(|path, manifest| ancestry(path).inherit(manifest, workspaces));
    let membership = Membership::of(&inherited, workspaces);
    let package = |(path, manifest): (&String, &contract::manifests::Manifest)| {
        let mut manifest = manifest.clone();
        for one in manifest.stated() {
            resolution::resolve(one, path, &inherited, &membership, pack)?;
        }
        Ok(Package::new(&pack.language, path, manifest, ancestry(path), &membership))
    };
    inherited.into_iter().map(package).collect()
}
