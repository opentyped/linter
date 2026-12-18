//! Where a name leads, as the lookup finds it.

use lang::DeclarationId;

use packaging::Source;
use word::path::starts;

use super::Site;
use crate::{Origin, Outside, Target};
use crate::{
    package::Borders,
    symbol::{Overloads, PartialMap},
    unit::Units,
};

/// Where a name leads: each case holds what it is, and no more.
#[derive(Clone, Debug)]
pub(crate) enum Resolution {
    /// One declaration of the project, in its one file.
    Declaration(DeclarationId),
    /// One type written in parts, in these files: its first part stands for all.
    Parts(DeclarationId, Vec<u32>),
    /// A file of the project, which passes on what is declared elsewhere.
    Reexport(u32, Export),
    /// A module declared in a file, which passes on these from outside.
    Passes(DeclarationId, Vec<Origin>),
    /// A file of the project, and no declaration in it.
    File(u32),
    /// All of something that is in these files: which of them, the name does not say.
    Several(Vec<u32>),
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

    /// Somewhere in `files`: none, one, or all of them.
    pub(crate) fn files(files: Vec<u32>) -> Self {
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
    pub(crate) fn file(units: Units, file: u32) -> Self {
        let nodes = &units.files[file as usize].declarations;
        if nodes.is_empty() { Self::File(file) } else { Self::Declaration(units.root(file)) }
    }

    /// The module `id`, which passes on `origins` from outside: the declaration where it passes on
    /// nothing.
    pub(crate) fn passes(id: DeclarationId, origins: Vec<Origin>) -> Self {
        if origins.is_empty() { Self::Declaration(id) } else { Self::Passes(id, origins) }
    }

    /// The file at `file`, which passes on `origins` from outside: the file where it passes on
    /// nothing.
    pub(crate) fn reexport(file: u32, origins: Vec<Origin>) -> Self {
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
    pub(crate) fn told(self, units: Units, overloads: &Overloads) -> Self {
        let file = |id: DeclarationId| units.file_of(id);
        let overload = |id: DeclarationId| overloads.contains(id);
        match self {
            Self::Declaration(id) if overload(id) => Self::File(file(id)),
            Self::Reexport(at, Export::Declaration(id)) if overload(id) => Self::File(at),
            Self::Passes(id, origins) if overload(id) => {
                Self::Reexport(file(id), Export::Outside(origins))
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
            Self::Declaration(id) => declared(id, file(id), Vec::new()),
            Self::Parts(_, files) | Self::Several(files) => Target::Several(files),
            Self::Reexport(at, Export::Declaration(id)) => declared(id, at, Vec::new()),
            Self::Reexport(file, Export::Outside(origins)) => Target::File { file, origins },
            Self::Passes(id, origins) => declared(id, file(id), origins),
            Self::File(file) => Target::File { file, origins: Vec::new() },
            Self::Outside(outside) => outside.into(),
        }
    }
}

/// Where `text`, named at `site`, leads when it is in no file here: the package from outside that a
/// manifest around it needs, as `borders` has them,, the root of the language's own library it starts with,
/// or nothing known.
pub(crate) fn outside(borders: &Borders, site: Site, text: &str) -> Outside {
    let language = site.language;
    if let Some(one) = borders.dependency(language, site.units.file_of(site.from), text) {
        return match one.source {
            Source::Local(_) => Outside::Unknown,
            _ => Outside::External(one.package.clone()),
        };
    }
    let separator = &language.definition.modules.separator;
    let library = language.definition.package.iter().flat_map(|package| &package.library);
    let mut library = library.filter(|root| starts(text, root, separator));
    library.next().map_or(Outside::Unknown, |root| Outside::Library(root.clone()))
}
