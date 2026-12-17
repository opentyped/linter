//! Packages: a name, a directory, and what its manifest says it depends on.

use std::{cmp::Reverse, slice, sync::Arc};

use lang::Language;
use word::path::{along, join, parent, within};

use crate::alias::{Alias, Aliases};
use crate::{Dependency, Entry, Manifest, Parent, Place, Source, Version};

/// Makes the directory `one` is taken from, when it is, start at the root: it is said from
/// `directory`.
pub(crate) fn rooted(one: &mut Dependency, directory: &str) {
    if let Source::Directory(path) = &mut one.source {
        *path = along(directory, path);
    }
}

/// What `entries` of the package in `directory` lead to. Of two names that say as much of the start,
/// the longer is meant: it is first.
fn offers(directory: &str, entries: &[Entry]) -> Aliases {
    let mut names: Vec<&str> = entries.iter().map(|one| &*one.name).collect();
    names.sort_by_key(|name| (Reverse(name.len()), *name));
    names.dedup();
    let alias = |name| {
        let paths = entries.iter().filter(|one| one.name == name && !one.path.is_empty());
        Alias::new(name, paths.map(|one| along(directory, &one.path)).collect())
    };
    names.into_iter().map(alias).collect()
}

/// A package of the project.
#[derive(Clone, Debug)]
pub struct Package {
    /// The language it is of.
    pub language: Arc<Language>,
    /// Its manifest's path.
    pub path: String,
    /// What that says. Directories are from the root, and what it has from other manifests is
    /// filled in.
    pub manifest: Manifest,
    /// The workspaces it may inherit from, the nearest first.
    pub inherits: Vec<usize>,
    /// What it has for others, by the names after its own.
    pub(crate) offers: Aliases,
    /// The workspaces it is in.
    pub(crate) workspaces: Vec<usize>,
    /// Whether one of those is taken where it fits, when that is known.
    pub links: Option<bool>,
}

impl Package {
    /// The package whose manifest is at `path` and says what is in it.
    pub(crate) fn new(language: &Arc<Language>, path: &str, mut manifest: Manifest) -> Self {
        let full = |directory: &String| match directory.as_str() {
            "" => parent(path).to_owned(),
            _ => join(parent(path), slice::from_ref(directory)),
        };
        manifest.roots = manifest.roots.iter().map(full).collect();
        manifest.programs = manifest.programs.iter().map(full).collect();
        let replaced = manifest.instead.iter_mut().map(|one| &mut one.by);
        for one in manifest.dependencies.iter_mut().chain(replaced) {
            rooted(one, parent(path));
        }
        Self {
            language: Arc::clone(language),
            path: path.to_owned(),
            offers: offers(parent(path), &manifest.entries),
            manifest,
            inherits: Vec::new(),
            workspaces: Vec::new(),
            links: None,
        }
    }

    /// Those of `packages` that the one at `at` inherits from by their place, the nearest first.
    pub(crate) fn above(packages: &[Self], at: usize) -> Vec<usize> {
        let (mut all, mut next) = (Vec::new(), at);
        while let Parent::At(place) = &packages[next].manifest.parent {
            match packages[next].find(packages, place) {
                Some(above) if above != at && !all.contains(&above) => all.push(above),
                _ => break,
            }
            next = all[all.len() - 1];
        }
        all
    }

    /// Which of `packages` is at `place`, as its manifest says it.
    pub(crate) fn find(&self, packages: &[Self], place: &Place) -> Option<usize> {
        let full = along(self.directory(), &place.path);
        let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
        let same = |one: &Self| name(&one.path) == name(&self.path);
        let at = |one: &Self| one.path == full || one.directory() == full && same(one);
        let called = |one: &Self| place.name.is_none() || one.manifest.name == place.name;
        let of = |one: &Self| match (&place.version, &one.manifest.version) {
            (Some(asked), Version::Is(version)) => asked == version,
            _ => true,
        };
        packages.iter().position(|one| at(one) && called(one) && of(one))
    }

    /// Where its manifest is.
    #[must_use]
    pub fn directory(&self) -> &str {
        parent(&self.path)
    }

    /// Where the files may be that it has for others by `name`, after its own.
    #[must_use]
    pub fn offered(&self, name: &str) -> Vec<String> {
        self.offers.lead(name).unwrap_or_default()
    }

    /// Whether it has nothing for others but what it says.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.manifest.entries.iter().any(|one| one.path.is_empty())
    }

    /// What code of others calls it; nothing when that is not known.
    #[must_use]
    pub fn called(&self) -> &str {
        self.manifest.called.as_deref().unwrap_or_default()
    }

    /// Whether code calls what it needs as its manifest does.
    #[must_use]
    pub fn calls_so(&self) -> bool {
        self.manifest.dependencies.iter().all(|one| one.called.is_some())
    }

    /// Where the modules of the program at `path` start, when it is one of several here.
    #[must_use]
    pub fn program(&self, path: &str) -> Option<String> {
        self.manifest.programs.iter().find_map(|programs| {
            let rest = path.strip_prefix(programs.as_str())?.strip_prefix('/')?;
            let name = rest.split(['/', '.']).next()?;
            Some(join(programs, &[name.to_owned()]))
        })
    }

    /// Whether it is worked on together with `other`.
    #[must_use]
    pub fn is_beside(&self, other: &Self) -> bool {
        self.workspaces.iter().any(|workspace| other.workspaces.contains(workspace))
    }

    /// Whether it is written in `language`.
    #[must_use]
    pub fn speaks(&self, language: &Language) -> bool {
        self.language.family() == language.family()
    }

    /// Whether the file at `path` is in its directory.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        within(self.directory(), path)
    }
}
