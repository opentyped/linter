use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::{Context as _, Result};
use word::path::parent;

use crate::{Manifest, Pack, Package, Project, Settings, Workspace};
use crate::{
    ancestry::Ancestry, contract, manifests::ManifestMap, membership::Membership, resolve::resolve,
};

/// The packages of a project, each filled in with what others say of it.
#[derive(Default)]
pub struct Packages {
    /// Each of them.
    pub all: Vec<Package>,
    /// What says which of them are worked on together.
    pub workspaces: Vec<Workspace>,
    /// The names there are for the project's own files, by family of languages.
    pub settings: HashMap<String, Settings>,
}

impl Packages {
    /// What the manifests, workspace files and alias files in `project` say, read by `packs`.
    /// Languages that share files share their packages: the first pack of each family reads them.
    ///
    /// # Errors
    ///
    /// When one of them cannot be read, or is none.
    pub fn read(project: Project, packs: &[Arc<Pack>]) -> Result<Self> {
        let mut families = HashSet::new();
        let packs: Vec<&Pack> = packs.iter().map(|one| &**one).collect();
        let packs: Vec<&Pack> =
            packs.into_iter().filter(|one| families.insert(one.language.family())).collect();
        let (mut all, mut workspaces) = (Vec::new(), Vec::new());
        for pack in &packs {
            let manifests = ManifestMap::read(project, pack)?;
            workspaces.extend(manifests.workspaces()?);
            let files = pack.workspaces().into_iter().flat_map(|name| project.find_named(name));
            for path in files {
                let mut says =
                    pack.workspace(&project.text(path)?).with_context(|| path.clone())?;
                contract::root_workspace(&mut says, parent(path));
                workspaces.push(Workspace::new(&pack.language, path, says)?);
            }
            all.extend(packages(&manifests, &workspaces, pack)?);
        }
        let settings = packs.iter().map(|pack| {
            Ok((pack.language.family().to_owned(), Settings::read(pack, project, &all)?))
        });
        let settings = settings.collect::<Result<_>>()?;
        Ok(Self { all, workspaces, settings })
    }
}

/// The packages `manifests` are, with what they inherit from `workspaces` and are members of,
/// and where what each takes is taken from, `pack` telling which versions fit.
fn packages(
    manifests: &ManifestMap,
    workspaces: &[Workspace],
    pack: &Pack,
) -> Result<Vec<Package>> {
    // Where a manifest's parents are does not change with what it inherits: it is walked again.
    let ancestry = |path: &str| Ancestry::of(path, manifests, workspaces);
    let inherited = manifests.map(|path, manifest| ancestry(path).inherit(manifest, workspaces));
    let membership = Membership::of(&inherited, workspaces);
    let package = |(path, manifest): (&String, &Manifest)| {
        let mut manifest = manifest.clone();
        for one in contract::stated(&mut manifest) {
            resolve(one, path, &membership, pack)?;
        }
        Ok(Package::new(&pack.language, path, manifest, ancestry(path), &membership))
    };
    inherited.into_iter().map(package).collect()
}
