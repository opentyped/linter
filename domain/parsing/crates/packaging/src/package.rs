//! A package of the project: one manifest of one family of languages.

mod exports;

use std::sync::Arc;

use lang::Language;
use relative_path::RelativePath;

use crate::inheritance::Ancestry;
use crate::membership::Membership;
use crate::pack::contract;
use crate::{Linking, Name, WorkspaceId};
use exports::Exports;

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
            exports: Exports::new(
                RelativePath::new(path).parent().map_or("", RelativePath::as_str),
                &manifest.layout.entries,
            ),
            manifest,
            inherits: ancestry.workspaces(),
            workspaces: membership.workspaces_of(path).to_vec(),
            linking: membership.linking(path),
        }
    }

    /// Where its manifest is.
    #[must_use]
    pub fn directory(&self) -> &str {
        RelativePath::new(&self.path).parent().map_or("", RelativePath::as_str)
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
