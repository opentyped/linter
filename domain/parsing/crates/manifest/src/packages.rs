use std::collections::{HashMap, HashSet};

use anyhow::Result;

use crate::{Ecosystem, Package, Project, Settings, Workspace, settle::settle};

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
    /// What the manifests, workspace files and settings in `project` say, read by `ecosystems`.
    ///
    /// # Errors
    ///
    /// When one of them cannot be read, or is none.
    pub fn read(project: Project, ecosystems: &[Ecosystem]) -> Result<Self> {
        let (mut all, mut workspaces) = (Vec::new(), Vec::new());
        // Languages that share files share the manifests too: each is one package.
        let mut families = HashSet::new();
        for ecosystem in ecosystems.iter().filter(|one| families.insert(one.language.family())) {
            let (more, roots) = ecosystem.read(project)?;
            all.extend(more);
            workspaces.extend(roots);
        }
        settle(&mut all, &workspaces, ecosystems)?;
        let read = |one: &Ecosystem| {
            Ok((one.language.family().to_owned(), Settings::read(one, project, &all)?))
        };
        let known =
            ecosystems.iter().filter(|one| one.language.definition.package.as_ref().is_some());
        let settings = known.map(read).collect::<Result<_>>()?;
        Ok(Self { all, workspaces, settings })
    }
}
