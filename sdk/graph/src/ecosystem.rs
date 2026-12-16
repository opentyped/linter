use std::{fs, path::Path, sync::Arc};

use anyhow::{Context as _, Result};
use lang::Language;
use packager::Packager;

use crate::{Package, Workspace, pattern::Pattern};

/// What knows the packages of one language.
#[derive(Clone)]
pub struct Ecosystem {
    /// The language.
    pub language: Arc<Language>,
    /// What reads its manifests.
    pub packager: Arc<Packager>,
}

impl Ecosystem {
    /// What its manifests and workspace files among `paths`, from `root`, say.
    pub(crate) fn read(
        &self,
        root: &Path,
        paths: &[String],
    ) -> Result<(Vec<Package>, Vec<Workspace>)> {
        let Some(packaging) = self.language.packaging() else { return Ok(Default::default()) };
        let called = |name: &str| {
            let name = Pattern::new(name);
            let called = |path: &&String| {
                path.rsplit('/').next().is_some_and(|own| name.fits(own).is_some())
            };
            let read = |path: &String| {
                let text = fs::read_to_string(root.join(path)).with_context(|| path.clone())?;
                Ok((path.clone(), text))
            };
            paths.iter().filter(called).map(read).collect::<Result<Vec<_>>>()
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
