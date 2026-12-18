//! Where a name leads.

use manifest::Source;
use word::path::starts;

use super::Site;
use crate::{Name, package::Packages};

/// What a name is outside the project.
#[derive(Clone, Debug)]
pub struct Origin {
    /// Its name there.
    pub name: Name,
    /// The package it is in, when that is known.
    pub target: Target,
}

/// Where what is named is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// In this file, an index into the project's files.
    File(u32),
    /// All of something that is in these files, as a namespace: which of them, the name does not say.
    Several(Vec<u32>),
    /// In a package from outside the project that its manifest names.
    External(String),
    /// Of what the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known: code that is generated, a mistake.
    Unknown,
}

impl Target {
    /// Where something is that is declared in `files`: none, one, or all of them.
    pub(crate) fn of(files: Vec<u32>) -> Self {
        match files.as_slice() {
            [] => Self::Unknown,
            [file] => Self::File(*file),
            _ => Self::Several(files),
        }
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
}
