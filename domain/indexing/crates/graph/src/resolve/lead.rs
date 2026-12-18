//! Where a name leads, as the lookup finds it.

use manifest::Source;
use word::path::starts;

use super::Site;
use crate::{Origin, Target};
use crate::{
    file::Files,
    package::Packages,
    symbol::Id,
    symbol::{Overloads, PartialMap},
};

/// Where a name leads: each case holds what it is, and no more.
#[derive(Clone, Debug)]
pub(crate) enum Lead {
    /// One declaration of the project, in its one file.
    Declaration(Id),
    /// One type written in parts, in these files: its first part stands for all.
    Parts(Id, Vec<u32>),
    /// A file of the project, which passes on what is declared elsewhere.
    Reexport(u32, Export),
    /// A module declared in a file, which passes on these from outside.
    Passes(Id, Vec<Origin>),
    /// Where it is, as the project says it, and no declaration: a file, files, a package from
    /// outside, the language's own library, or nothing known.
    Target(Target),
}

/// What a file passes on.
#[derive(Clone, Debug)]
pub(crate) enum Export {
    /// A declaration of another file.
    Declaration(Id),
    /// Something outside the project: one of these, the last import of it says which.
    Outside(Vec<Origin>),
}

impl Lead {
    /// Somewhere in `files`: none, one, or all of them.
    pub(crate) fn files(files: Vec<u32>) -> Self {
        match files.as_slice() {
            [] => Self::Target(Target::Unknown),
            [file] => Self::Target(Target::File(*file)),
            _ => Self::Target(Target::Several(files)),
        }
    }

    /// Somewhere in the files of `files` that `nodes` are in, of one name, which of them not said,
    /// with the files of the types in parts `partial` has.
    pub(crate) fn among(files: Files, partial: &PartialMap, nodes: &[u32]) -> Self {
        Self::files(partial.spread(files, nodes).0)
    }

    /// What `nodes` of `files`, of one name, are: the first, when they are one thing, as
    /// `partial` says, or in one file; else the files they are in.
    pub(crate) fn declared(files: Files, partial: &PartialMap, nodes: &[u32]) -> Self {
        let (files, one) = partial.spread(files, nodes);
        match (one, files.len()) {
            (None, _) => Self::files(files),
            (Some(one), 1) => Self::Declaration(one.into()),
            (Some(one), _) => Self::Parts(one.into(), files),
        }
    }

    /// The file at `file` of `files`, by the declaration that is the file itself where it has one.
    pub(crate) fn file(files: Files, file: u32) -> Self {
        let nodes = &files.all[file as usize].nodes;
        if nodes.is_empty() {
            Self::Target(Target::File(file))
        } else {
            Self::Declaration(nodes.start.into())
        }
    }

    /// Where `text`, named at `site`, leads when it is in no file here: the package from outside
    /// that a manifest of `packages` around it needs, the root of the language's own library it
    /// starts with, or nothing known.
    pub(crate) fn outside(packages: &Packages, site: Site, text: &str) -> Self {
        let language = site.language;
        if let Some(one) = packages.dependency(language, &site.from.file().path, text) {
            return match one.source {
                Source::Directory(_) => Self::Target(Target::Unknown),
                _ => Self::Target(Target::External(one.package.clone())),
            };
        }
        let separator = &language.imports().separator;
        let library = language.definition.package.iter().flat_map(|package| &package.library);
        let mut library = library.filter(|root| starts(text, root, separator));
        library.next().map_or(Self::Target(Target::Unknown), |root| {
            Self::Target(Target::Library(root.clone()))
        })
    }

    /// The module `id`, which passes on `origins` from outside: the declaration where it passes on
    /// nothing.
    pub(crate) fn passes(id: Id, origins: Vec<Origin>) -> Self {
        if origins.is_empty() { Self::Declaration(id) } else { Self::Passes(id, origins) }
    }

    /// The file at `file`, which passes on `origins` from outside: the file where it passes on
    /// nothing.
    pub(crate) fn reexport(file: u32, origins: Vec<Origin>) -> Self {
        if origins.is_empty() {
            Self::Target(Target::File(file))
        } else {
            Self::Reexport(file, Export::Outside(origins))
        }
    }

    /// Whether nothing is known of where it is.
    pub(crate) const fn is_unknown(&self) -> bool {
        matches!(self, Self::Target(Target::Unknown))
    }

    /// The declaration it is, wherever that is written.
    pub(crate) const fn declaration(&self) -> Option<Id> {
        match self {
            Self::Declaration(id)
            | Self::Parts(id, _)
            | Self::Passes(id, _)
            | Self::Reexport(_, Export::Declaration(id)) => Some(*id),
            _ => None,
        }
    }

    /// What it is outside the project, where a file or module of it only passes that on.
    pub(crate) fn origins(&self) -> &[Origin] {
        match self {
            Self::Passes(_, origins) | Self::Reexport(_, Export::Outside(origins)) => origins,
            _ => &[],
        }
    }

    /// The same, but of a function that has another of its name beside it, as `overloads` says,
    /// only the file: which of them is called, the types of what is passed say.
    pub(crate) fn told(self, files: Files, overloads: &Overloads) -> Self {
        let file = |id: Id| files.nodes[u32::from(id) as usize].file;
        let overload = |id: Id| overloads.contains(id.into());
        match self {
            Self::Declaration(id) if overload(id) => Self::Target(Target::File(file(id))),
            Self::Reexport(at, Export::Declaration(id)) if overload(id) => {
                Self::Target(Target::File(at))
            }
            Self::Passes(id, origins) if overload(id) => {
                Self::Reexport(file(id), Export::Outside(origins))
            }
            other => other,
        }
    }

    /// What the project says of it, in `files`: where it is, the declaration when it is one in one
    /// file, and what it is outside.
    pub(crate) fn split(self, files: Files) -> (Target, Option<u32>, Vec<Origin>) {
        let file = |id: Id| files.nodes[u32::from(id) as usize].file;
        match self {
            Self::Declaration(id) => (Target::File(file(id)), Some(id.into()), Vec::new()),
            Self::Parts(_, files) => (Target::Several(files), None, Vec::new()),
            Self::Reexport(at, Export::Declaration(id)) => {
                (Target::File(at), Some(id.into()), Vec::new())
            }
            Self::Reexport(at, Export::Outside(origins)) => (Target::File(at), None, origins),
            Self::Passes(id, origins) => (Target::File(file(id)), Some(id.into()), origins),
            Self::Target(target) => (target, None, Vec::new()),
        }
    }
}

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}
