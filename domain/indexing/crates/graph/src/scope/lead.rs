//! Where a name leads, as the lookup finds it.

use manifest::Source;
use word::path::starts;

use super::Site;
use crate::{Origin, Target};
use crate::{
    file::Files,
    package::Packages,
    symbol::Id,
    symbol::{Overloads, Table},
};

/// Where a name leads: each case holds what it is, and no more.
#[derive(Clone, Debug)]
pub(crate) enum Lead {
    /// One declaration of the project, in its one file.
    Declaration(Id),
    /// One type written in parts, in these files: its first part stands for all.
    Parts(Id, Vec<u32>),
    /// A file of the project, and no declaration in it.
    File(u32),
    /// All of something that is in these files, as a namespace: which of them, the name does not say.
    Files(Vec<u32>),
    /// A file of the project, which passes on what is declared elsewhere.
    Reexport(u32, Passed),
    /// A module declared in a file, which passes on these from outside.
    Passes(Id, Vec<Origin>),
    /// A package from outside the project that a manifest names.
    External(String),
    /// What the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known: code that is generated, a mistake.
    Unknown,
}

/// What a file passes on.
#[derive(Clone, Debug)]
pub(crate) enum Passed {
    /// A declaration of another file.
    Declaration(Id),
    /// Something outside the project: one of these, the last import of it says which.
    Outside(Vec<Origin>),
}

impl Lead {
    /// Somewhere in `files`: none, one, or all of them.
    pub(crate) fn files(files: Vec<u32>) -> Self {
        match files.as_slice() {
            [] => Self::Unknown,
            [file] => Self::File(*file),
            _ => Self::Files(files),
        }
    }

    /// Somewhere in the files `nodes` of `table` are in, of one name, which of them not said.
    pub(crate) fn among(table: &Table, nodes: &[u32]) -> Self {
        Self::files(table.partial.spread(table.files, nodes).0)
    }

    /// What `nodes` of `table`, of one name, are: the first, when they are one thing, or in one
    /// file; else the files they are in.
    pub(crate) fn declared(table: &Table, nodes: &[u32]) -> Self {
        let (files, one) = table.partial.spread(table.files, nodes);
        match (one, files.len()) {
            (None, _) => Self::files(files),
            (Some(one), 1) => Self::Declaration(one.into()),
            (Some(one), _) => Self::Parts(one.into(), files),
        }
    }

    /// The file at `file` of `files`, by the declaration that is the file itself where it has one.
    pub(crate) fn file(files: Files, file: u32) -> Self {
        let nodes = &files.all[file as usize].nodes;
        if nodes.is_empty() { Self::File(file) } else { Self::Declaration(nodes.start.into()) }
    }

    /// Where `text`, named at `site`, leads when it is in no file here: the package from outside
    /// that a manifest of `packages` around it needs, the root of the language's own library it
    /// starts with, or nothing known.
    pub(crate) fn outside(packages: &Packages, site: Site, text: &str) -> Self {
        let language = site.language;
        if let Some(one) = packages.dependency(language, &site.from.file().path, text) {
            return match one.source {
                Source::Directory(_) => Self::Unknown,
                _ => Self::External(one.package.clone()),
            };
        }
        let separator = &language.imports().separator;
        let library = language.definition.package.iter().flat_map(|package| &package.library);
        let mut library = library.filter(|root| starts(text, root, separator));
        library.next().map_or(Self::Unknown, |root| Self::Library(root.clone()))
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
            Self::File(file)
        } else {
            Self::Reexport(file, Passed::Outside(origins))
        }
    }

    /// The declaration it is, wherever that is written.
    pub(crate) const fn declaration(&self) -> Option<Id> {
        match self {
            Self::Declaration(id)
            | Self::Parts(id, _)
            | Self::Passes(id, _)
            | Self::Reexport(_, Passed::Declaration(id)) => Some(*id),
            _ => None,
        }
    }

    /// What it is outside the project, where a file or module of it only passes that on.
    pub(crate) fn origins(&self) -> &[Origin] {
        match self {
            Self::Passes(_, origins) | Self::Reexport(_, Passed::Outside(origins)) => origins,
            _ => &[],
        }
    }

    /// The same, but of a function that has another of its name beside it, as `overloads` says,
    /// only the file: which of them is called, the types of what is passed say.
    pub(crate) fn told(self, files: Files, overloads: &Overloads) -> Self {
        let file = |id: Id| files.nodes[u32::from(id) as usize].file;
        let overload = |id: Id| overloads.contains(id.into());
        match self {
            Self::Declaration(id) if overload(id) => Self::File(file(id)),
            Self::Reexport(at, Passed::Declaration(id)) if overload(id) => Self::File(at),
            Self::Passes(id, origins) if overload(id) => {
                Self::Reexport(file(id), Passed::Outside(origins))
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
            Self::Parts(_, files) | Self::Files(files) => {
                (Target::Several(files), None, Vec::new())
            }
            Self::File(at) => (Target::File(at), None, Vec::new()),
            Self::Reexport(at, Passed::Declaration(id)) => {
                (Target::File(at), Some(id.into()), Vec::new())
            }
            Self::Reexport(at, Passed::Outside(origins)) => (Target::File(at), None, origins),
            Self::Passes(id, origins) => (Target::File(file(id)), Some(id.into()), origins),
            Self::External(name) => (Target::External(name), None, Vec::new()),
            Self::Library(root) => (Target::Library(root), None, Vec::new()),
            Self::Unknown => (Target::Unknown, None, Vec::new()),
        }
    }
}
