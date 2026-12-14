//! Packages: a name, a directory, and what its manifest says it depends on.

use std::{slice, sync::Arc};

use anyhow::{Context as _, Result};

use crate::{
    Language,
    definition::Package as Rules,
    manifest::{Manifest, Stated},
    module::{join, parent, within},
};

/// A package of the project. Names are as code writes them.
pub(crate) struct Package {
    pub(crate) language: Arc<Language>,
    /// Empty when its manifest has none.
    pub(crate) name: String,
    /// Where its manifest is.
    pub(crate) directory: String,
    /// Where its modules may start.
    pub(crate) sources: Vec<String>,
    /// The manifest's path.
    pub(crate) manifest: String,
    pub(crate) dependencies: Vec<Stated>,
    /// What only its tests and tools use.
    pub(crate) development: Vec<Stated>,
    /// What packages below it refer to by name.
    pub(crate) shared: Vec<Stated>,
}

impl Package {
    /// The package whose manifest is at `path` and says `text`.
    pub(crate) fn read(
        language: &Arc<Language>,
        rules: &Rules,
        path: &str,
        text: &str,
    ) -> Result<Self> {
        let stated = Manifest::read(rules, text).with_context(|| path.to_owned())?;
        let written = |name: &str| match &rules.rename {
            Some([from, to]) => name.replace(from, to),
            None => name.to_owned(),
        };
        let depends = |one: &Stated| Stated {
            name: written(&one.name),
            package: written(&one.package),
            line: one.line,
        };
        let directory = parent(path).to_owned();
        let source = |source: &String| match source.as_str() {
            "" => directory.clone(),
            _ => join(&directory, slice::from_ref(source)),
        };
        Ok(Self {
            language: Arc::clone(language),
            name: stated.name.as_deref().map_or_else(String::new, written),
            sources: rules.sources.iter().map(source).collect(),
            directory,
            manifest: path.to_owned(),
            dependencies: stated.dependencies.iter().map(depends).collect(),
            development: stated.development.iter().map(depends).collect(),
            shared: stated.shared.iter().map(depends).collect(),
        })
    }

    /// Whether code calls packages what manifests do.
    pub(crate) fn called_so(&self) -> bool {
        self.language.manifest.package.as_ref().is_some_and(|rules| rules.called_so)
    }

    /// Everything it names, whatever for.
    pub(crate) fn declared(&self) -> impl Iterator<Item = &Stated> {
        self.dependencies.iter().chain(&self.development)
    }

    /// Takes what `workspace` around it says its dependencies are.
    pub(crate) fn share(&mut self, workspace: &[Stated]) {
        for dependency in self.dependencies.iter_mut().chain(&mut self.development) {
            let shared = workspace.iter().find(|shared| shared.name == dependency.name);
            if let Some(shared) = shared.filter(|_| dependency.package == dependency.name) {
                dependency.package.clone_from(&shared.package);
            }
        }
    }

    /// Whether it is written in `language`.
    pub(crate) fn speaks(&self, language: &Language) -> bool {
        self.language.family() == language.family()
    }

    /// Whether the file at `path` is in its directory.
    pub(crate) fn holds(&self, path: &str) -> bool {
        within(&self.directory, path)
    }
}
