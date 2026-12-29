//! Where a name leads, as the lookup finds it.

use lang::DeclarationId;

use crate::{
    FileId, Origin, Outside, Target,
    module::Place,
    symbol::{Overloads, PartialMap},
    unit::Units,
};

/// Where a name leads: each case holds what it is, and no more.
#[derive(Clone, Debug)]
pub(crate) enum Resolution {
    /// One declaration of the project, in its one file.
    Declaration(DeclarationId),
    /// A unique method after checking the arguments against all visible overloads.
    Selected(DeclarationId),
    /// The base is known, but these trailing selectors were not resolved.
    Prefix { node: DeclarationId, via: FileId, remaining: usize },
    /// One type written in parts, in these files: its first part stands for all.
    Parts(DeclarationId, Vec<FileId>),
    /// A file of the project, which passes on what is declared elsewhere.
    Reexport(FileId, Export),
    /// A module declared in a file, which passes on these from outside.
    Passes(DeclarationId, Vec<Origin>),
    /// A file of the project, and no declaration in it.
    File(FileId),
    /// All of something that is in these files: which of them, the name does not say.
    Several(Vec<FileId>),
    /// Nothing of the project: a package from outside, the language's own library, or nothing
    /// known.
    Outside(Outside),
}

/// What a file passes on.
#[derive(Clone, Debug)]
pub(crate) enum Export {
    /// A declaration of another file.
    Declaration(DeclarationId),
    /// Something outside the project: one of these, the last import of it says which.
    Outside(Vec<Origin>),
}

impl Resolution {
    /// Nothing known of where it is.
    pub(crate) const UNKNOWN: Self = Self::Outside(Outside::Unknown);

    /// The namespace spans all of its files. An unknown member cannot be assigned to any of them.
    pub(super) fn namespace(place: &Place) -> Self {
        if place.rest.is_empty() { Self::files(place.files.to_vec()) } else { Self::UNKNOWN }
    }

    /// Somewhere in `files`: none, one, or all of them.
    pub(crate) fn files(files: Vec<FileId>) -> Self {
        match files.as_slice() {
            [] => Self::UNKNOWN,
            [file] => Self::File(*file),
            _ => Self::Several(files),
        }
    }

    /// Somewhere in the files of `units` that `nodes` are in, of one name, which of them not said,
    /// with the files of the types in parts `partial` has.
    pub(crate) fn among(units: Units, partial: &PartialMap, nodes: &[DeclarationId]) -> Self {
        Self::files(partial.spread(units, nodes).0)
    }

    /// What `nodes` of `units`, of one name, are: the first, when they are one thing, as
    /// `partial` says, or in one file; else the files they are in.
    pub(crate) fn declared(units: Units, partial: &PartialMap, nodes: &[DeclarationId]) -> Self {
        let (files, one) = partial.spread(units, nodes);
        match (one, files.len()) {
            (None, _) => Self::files(files),
            (Some(one), 1) => Self::Declaration(one),
            (Some(one), _) => Self::Parts(one, files),
        }
    }

    /// The file at `file` of `units`, by the declaration that is the file itself where it has one.
    pub(crate) fn file(units: Units, file: FileId) -> Self {
        let nodes = &units.files[file.index()].declarations;
        if nodes.is_empty() { Self::File(file) } else { Self::Declaration(units.root(file)) }
    }

    /// The module `id`, which passes on `origins` from outside: the declaration where it passes on
    /// nothing.
    pub(crate) fn passes(id: DeclarationId, origins: Vec<Origin>) -> Self {
        if origins.is_empty() { Self::Declaration(id) } else { Self::Passes(id, origins) }
    }

    /// The file at `file`, which passes on `origins` from outside: the file where it passes on
    /// nothing.
    pub(crate) fn reexport(file: FileId, origins: Vec<Origin>) -> Self {
        if origins.is_empty() {
            Self::File(file)
        } else {
            Self::Reexport(file, Export::Outside(origins))
        }
    }

    /// Whether nothing is known of where it is.
    pub(crate) const fn is_unknown(&self) -> bool {
        matches!(self, Self::Outside(Outside::Unknown))
    }

    /// The declaration it is, wherever that is written.
    pub(crate) const fn declaration(&self) -> Option<DeclarationId> {
        match self {
            Self::Declaration(id)
            | Self::Selected(id)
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

    /// An overload identifies a file even when the argument types are unknown.
    pub(crate) fn told(self, units: Units, overloads: &Overloads) -> Target {
        let selected = matches!(self, Self::Selected(_));
        match self.target(units) {
            Target::Declaration { id, file, origins } if !selected && overloads.contains(id) => {
                Target::File { file, defined: Some(units.file_of(id)), origins }
            }
            other => other,
        }
    }

    /// Where it leads, as the project says it, in `units`: the declaration only where it is one in
    /// one file.
    pub(crate) fn target(self, units: Units) -> Target {
        let file = |id: DeclarationId| units.file_of(id);
        let declared = |id, file, origins| Target::Declaration { id, file, origins };
        match self {
            Self::Declaration(id) | Self::Selected(id) => declared(id, file(id), Vec::new()),
            Self::Prefix { node, via, .. } => declared(node, via, Vec::new()),
            Self::Parts(_, files) | Self::Several(files) => Target::Several(files),
            Self::Reexport(at, Export::Declaration(id)) => declared(id, at, Vec::new()),
            Self::Reexport(file, Export::Outside(origins)) => {
                Target::File { file, defined: None, origins }
            }
            Self::Passes(id, origins) => declared(id, file(id), origins),
            Self::File(file) => Target::File { file, defined: None, origins: Vec::new() },
            Self::Outside(outside) => outside.into(),
        }
    }
}
