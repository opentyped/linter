use std::sync::Arc;

use anyhow::{Context as _, Result};
use lang::Language;
use packager::{Aliasing, Covers, Packager};

use crate::{
    Package, Workspace,
    folder::Folder,
    module::{along, parent},
    pattern::Pattern,
};

/// What knows the packages of one language.
#[derive(Clone)]
pub struct Ecosystem {
    /// The language.
    pub language: Arc<Language>,
    /// What reads its manifests.
    pub packager: Arc<Packager>,
}

impl Ecosystem {
    /// What its manifests and workspace files in `folder` say.
    pub(crate) fn read(&self, folder: Folder) -> Result<(Vec<Package>, Vec<Workspace>)> {
        let Some(packaging) = self.language.packaging() else { return Ok(Default::default()) };
        let called = |name: &str| {
            let name = Pattern::new(name);
            let called = folder.called(|own| name.fits(own).is_some());
            called.map(|path| Ok((path.clone(), folder.text(path)?))).collect::<Result<Vec<_>>>()
        };
        let manifests = packaging.manifest.as_deref().map(called).transpose()?.unwrap_or_default();
        let packages = self.packages(&manifests)?;
        let roots = packages.iter().filter_map(|package| {
            let says = package.manifest.workspace.clone()?;
            Some(Workspace::new(&self.language, &package.path, says))
        });
        let mut workspaces: Vec<Workspace> = roots.collect();
        let files = packaging.workspace.as_deref().map(called).transpose()?;
        for (path, text) in files.into_iter().flatten() {
            let says = self.packager.gather(&text).with_context(|| path.clone())?;
            workspaces.push(Workspace::new(&self.language, &path, says));
        }
        Ok((packages, workspaces))
    }

    /// What the settings file at `path` says, with what it takes from others, and the directory its
    /// names are from. A path is from the root, or from who asks.
    pub(crate) fn says(
        &self,
        folder: Folder,
        packages: &[Package],
        path: &str,
        seen: &mut Vec<String>,
    ) -> Result<(String, Aliasing)> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let directory = parent(path).to_owned();
        if seen.iter().any(|one| one == path) {
            return Ok((directory, nothing()));
        }
        seen.push(path.to_owned());
        let own = self.packager.aliases(name, &folder.text(path)?);
        let own = own.with_context(|| format!("{path}: fix it, or `ignore` it in arch.spec"))?;
        let mut own = own.unwrap_or_else(nothing);
        let covers = &mut own.covers;
        let covers = [&mut covers.files, &mut covers.include, &mut covers.exclude];
        let spots = covers.into_iter().flatten().flatten().chain(&mut own.base);
        for spot in spots.filter(|spot| !spot.asker) {
            spot.path = along(&directory, &spot.path);
        }
        // The last it takes something from comes before others.
        let (mut from, mut names) = (directory, own.names.take());
        for other in own.extends.iter().rev().filter_map(|one| folder.meant(packages, path, one)) {
            let (where_from, other) = self.says(folder, packages, &other, seen)?;
            if names.is_none() && other.names.is_some() {
                (from, names) = (where_from, other.names);
            }
            own.base = own.base.or(other.base);
            own.covers.files = own.covers.files.or(other.covers.files);
            own.covers.include = own.covers.include.or(other.covers.include);
            own.covers.exclude = own.covers.exclude.or(other.covers.exclude);
        }
        seen.pop();
        Ok((from, Aliasing { names, ..own }))
    }

    /// Each of `manifests`, paths and texts. One that inherits from others is read again with
    /// those: where they are is only known from what each says.
    fn packages(&self, manifests: &[(String, String)]) -> Result<Vec<Package>> {
        let alone = manifests.iter().map(|(path, text)| self.package(path, text, &[]));
        let alone: Vec<Package> = alone.collect::<Result<_>>()?;
        let whole = manifests.iter().enumerate().map(|(at, (path, text))| {
            let above = Package::above(&alone, at).into_iter().map(|at| manifests[at].1.clone());
            match above.collect::<Vec<_>>().as_slice() {
                [] => Ok(alone[at].clone()),
                above => self.package(path, text, above),
            }
        });
        whole.collect()
    }

    fn package(&self, path: &str, text: &str, above: &[String]) -> Result<Package> {
        let manifest = self.packager.read(text, above).with_context(|| path.to_owned())?;
        Ok(Package::new(&self.language, path, manifest))
    }
}

/// What a file says that says nothing.
const fn nothing() -> Aliasing {
    let covers = Covers { files: None, include: None, exclude: None };
    Aliasing { extends: Vec::new(), refers: Vec::new(), base: None, names: None, covers }
}
