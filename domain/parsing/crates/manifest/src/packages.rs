use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::{Context as _, Result};

use crate::{Pack, Package, Project, Settings, Workspace, pattern::Pattern, settle::settle};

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
        let packs: Vec<&Pack> = packs
            .iter()
            .map(|one| &**one)
            .filter(|one| families.insert(one.language.family()))
            .collect();
        let (mut all, mut workspaces) = (Vec::new(), Vec::new());
        for pack in &packs {
            let more = read(project, pack)?;
            let roots = more.iter().filter_map(|package| {
                let says = package.manifest.workspace.clone()?;
                Some(Workspace::new(&pack.language, &package.path, says))
            });
            workspaces.extend(roots.collect::<Result<Vec<_>>>()?);
            for (path, text) in texts(project, pack.workspaces())? {
                let says = pack.workspace(&text).with_context(|| path.clone())?;
                workspaces.push(Workspace::new(&pack.language, &path, says)?);
            }
            all.extend(more);
        }
        settle(&mut all, &workspaces, &packs)?;
        let settings = packs.iter().map(|pack| {
            Ok((pack.language.family().to_owned(), Settings::read(pack, project, &all)?))
        });
        let settings = settings.collect::<Result<_>>()?;
        Ok(Self { all, workspaces, settings })
    }
}

/// The paths and texts of the files `name` names in `project`.
fn texts(project: Project, name: Option<Pattern>) -> Result<Vec<(String, String)>> {
    let named = name.into_iter().flat_map(|name| project.find_named(name));
    named.map(|path| Ok((path.clone(), project.text(path)?))).collect()
}

/// What the manifests `pack` reads in `project` say. One that inherits from others is read again
/// with those: where they are is only known from what each says.
fn read(project: Project, pack: &Pack) -> Result<Vec<Package>> {
    let manifests = texts(project, pack.manifests())?;
    let package = |path: &str, text: &str, above: &[String]| {
        let manifest = pack.manifest(text, above).with_context(|| path.to_owned())?;
        Ok(Package::new(&pack.language, path, manifest))
    };
    let alone = manifests.iter().map(|(path, text)| package(path, text, &[]));
    let alone: Vec<Package> = alone.collect::<Result<_>>()?;
    let whole = manifests.iter().enumerate().map(|(at, (path, text))| {
        let above = Package::above(&alone, at).into_iter().map(|at| manifests[at].1.clone());
        match above.collect::<Vec<_>>().as_slice() {
            [] => Ok(alone[at].clone()),
            above => package(path, text, above),
        }
    });
    whole.collect()
}
