//! A package of the project: one manifest of one family of languages, and the names it offers after its own:
//! `pkg/utils`.

use std::{cmp::Reverse, sync::Arc};

use lang::Language;
use relative_path::RelativePath;

use crate::{
    Entry, Linking, Name, WorkspaceId,
    alias::{Alias, Aliases},
    contract,
    inheritance::Ancestry,
    membership::Membership,
};
#[cfg(test)]
use crate::{Version, Visibility};

/// A package of the project.
#[derive(Clone, Debug)]
pub struct Package {
    /// The language it is of.
    pub language: Arc<Language>,
    /// Its manifest's path.
    pub path: String,
    /// What that says, with what it has from other manifests filled in. Directories are from the
    /// root, but in what it says as a workspace: its Workspace has those.
    pub manifest: contract::manifests::Manifest,
    /// The workspaces it may inherit from, the nearest first.
    pub inherits: Vec<WorkspaceId>,
    /// What it has for others, by the names after its own.
    exports: Exports,
    /// The workspaces it is a member of.
    workspaces: Vec<WorkspaceId>,
    /// When those take one of their members for what it needs.
    pub linking: Linking,
}

impl Package {
    /// The package whose manifest is at `path` and says `manifest`, of `language`: it inherits
    /// from what `ancestry` says, and is a member of what `membership` says.
    pub(crate) fn new(
        language: &Arc<Language>,
        path: &str,
        manifest: contract::manifests::Manifest,
        ancestry: Ancestry,
        membership: &Membership,
    ) -> Self {
        Self {
            language: Arc::clone(language),
            path: path.to_owned(),
            exports: Exports::new(path::directory(path), &manifest.layout.entries),
            manifest,
            inherits: ancestry.workspaces(),
            workspaces: membership.workspaces_of(path).to_vec(),
            linking: membership.linking(path),
        }
    }

    /// Where its manifest is.
    #[must_use]
    pub fn directory(&self) -> &str {
        path::directory(&self.path)
    }

    /// Where the files may be that it has for others by `name`, after its own.
    #[must_use]
    pub fn exported(&self, name: &str) -> Vec<String> {
        self.exports.paths(name).unwrap_or_default()
    }

    /// Whether it has nothing for others but what it says.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.exports.is_closed()
    }

    /// What code of others calls it; nothing when that is not known.
    #[must_use]
    pub fn called(&self) -> &str {
        self.manifest.called.as_deref().unwrap_or_default()
    }

    /// Whether its code names every package it needs by a name its manifest says.
    #[must_use]
    pub fn names_dependencies(&self) -> bool {
        self.manifest.dependencies.iter().all(|one| one.called != Name::Namespaced)
    }

    /// Where the modules of the program at `path` start, when it is one of several here.
    #[must_use]
    pub fn program(&self, path: &str) -> Option<String> {
        self.manifest.layout.programs.iter().find_map(|programs| {
            let rest = path.strip_prefix(programs.as_str())?.strip_prefix('/')?;
            let name = rest.split(['/', '.']).next()?;
            Some(RelativePath::new(programs).join(name).into_string())
        })
    }

    /// Whether it is a member of a workspace with `other`.
    #[must_use]
    pub fn shares_workspace(&self, other: &Self) -> bool {
        self.workspaces.iter().any(|workspace| other.workspaces.contains(workspace))
    }

    /// Whether it is of the family of `language`, whose languages share their packages.
    #[must_use]
    pub fn is_of_family(&self, language: &Language) -> bool {
        self.language.definition.family() == language.definition.family()
    }

    /// Whether the file at `path` is in its directory.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        RelativePath::new(path).starts_with(self.directory())
    }
}

#[cfg(test)]
impl Package {
    /// One that code calls `called`, whose manifest is at `path` and says nothing else, of a
    /// language without grammars.
    pub(crate) fn bare(called: &str, path: &str) -> anyhow::Result<Self> {
        let definition = r#"
            name = "bare"
            grammars = []
            installed = []
            imports = { separator = "/", here = "anywhere" }
            query = { text = "" }
        "#;
        let none = |_: &str, _| Ok(Vec::new());
        let language = Language::new(&wasmtime::Engine::default(), definition.parse()?, none)?;
        let layout = contract::manifests::Layout {
            roots: Vec::new(),
            programs: Vec::new(),
            entries: Vec::new(),
        };
        let manifest = contract::manifests::Manifest {
            name: None,
            called: Some(called.to_owned()),
            version: Version::Unsaid,
            inherits: None,
            workspace: None,
            layout,
            dependencies: Vec::new(),
            visibility: Visibility::Declared,
            replacements: Vec::new(),
        };
        Ok(Self {
            language,
            path: path.to_owned(),
            exports: Exports::new(path::directory(path), &manifest.layout.entries),
            manifest,
            inherits: Vec::new(),
            workspaces: Vec::new(),
            linking: Linking::Unknown,
        })
    }
}

/// The names a package offers after its own, the package itself the empty one.
#[derive(Clone, Debug)]
pub(crate) struct Exports {
    /// Of two names that fix as much of a text, the longer comes first: it is meant.
    aliases: Aliases,
    /// Whether what it does not offer leads nowhere.
    closed: bool,
}

impl Exports {
    /// What `entries` of the package in `directory` offer.
    pub(crate) fn new(directory: &str, entries: &[Entry]) -> Self {
        let mut names: Vec<&str> = entries.iter().map(|one| &*one.name).collect();
        names.sort_by_key(|name| (Reverse(name.len()), *name));
        names.dedup();
        let alias = |name| {
            let paths = entries.iter().filter(|one| one.name == name && !one.path.is_empty());
            let from =
                |one: &Entry| RelativePath::new(directory).join_normalized(&one.path).into_string();
            Alias::new(name, paths.map(from).collect())
        };
        let closed = entries.iter().any(|one| one.path.is_empty());
        Self { aliases: names.into_iter().map(alias).collect(), closed }
    }

    /// Where `name` leads, when it is exported.
    pub(crate) fn paths(&self, name: &str) -> Option<Vec<String>> {
        self.aliases.paths(name)
    }

    pub(crate) const fn is_closed(&self) -> bool {
        self.closed
    }
}
