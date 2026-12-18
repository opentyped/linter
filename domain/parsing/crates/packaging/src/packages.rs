use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::Result;

use crate::pack::manifests;
use crate::{Pack, Package, Tree, Workspace, alias};
use crate::{
    manifest::{self, Ancestry, Membership},
    source::resolve,
};

/// The packages of a project, each filled in with what others say of it.
#[derive(Default)]
pub struct Packages {
    /// Each of them.
    pub all: Vec<Package>,
    /// What says which of them are worked on together.
    pub workspaces: Vec<Workspace>,
    /// The names there are for the project's own files, by family of languages.
    pub aliases: HashMap<String, alias::Files>,
}

impl Packages {
    /// What the manifests, workspace files and alias files in `tree` say, read by `packs`.
    /// Languages that share files share their packages: the first pack of each family reads them.
    ///
    /// # Errors
    ///
    /// When one of them cannot be read, or is none.
    pub fn read(tree: Tree, packs: &[Arc<Pack>]) -> Result<Self> {
        let mut families = HashSet::new();
        let packs: Vec<&Arc<Pack>> = packs
            .iter()
            .filter(|one| families.insert(one.language.definition.family().to_owned()))
            .collect();
        let (mut all, mut workspaces) = (Vec::new(), Vec::new());
        for pack in &packs {
            let manifests = manifest::Map::read(tree, pack)?;
            workspaces.extend(manifests.workspaces()?);
            let files = pack.workspace_name().into_iter().flat_map(|name| tree.find_by_name(name));
            for path in files {
                workspaces.push(Workspace::read(tree, pack, path)?);
            }
            all.extend(packages(&manifests, &workspaces, pack)?);
        }
        let aliases = packs.iter().map(|pack| {
            Ok((
                pack.language.definition.family().to_owned(),
                alias::Files::read(pack, tree, &all)?,
            ))
        });
        let aliases = aliases.collect::<Result<_>>()?;
        Ok(Self { all, workspaces, aliases })
    }
}

/// The packages `manifests` are, with what they inherit from `workspaces` and are members of,
/// and where what each takes is taken from, `pack` telling which versions fit.
fn packages(
    manifests: &manifest::Map,
    workspaces: &[Workspace],
    pack: &Pack,
) -> Result<Vec<Package>> {
    // Where a manifest's parents are does not change with what it inherits: it is walked again.
    let ancestry = |path: &str| Ancestry::of(path, manifests, workspaces);
    let inherited = manifests.map(|path, manifest| ancestry(path).inherit(manifest, workspaces));
    let membership = Membership::of(&inherited, workspaces);
    let package = |(path, manifest): (&String, &manifests::Package)| {
        let mut manifest = manifest.clone();
        for one in manifest.stated() {
            resolve(one, path, &inherited, &membership, pack)?;
        }
        Ok(Package::new(&pack.language, path, manifest, ancestry(path), &membership))
    };
    inherited.into_iter().map(package).collect()
}
