//! A file of the project.

use std::{fs, io::ErrorKind, path::Path};

use crate::{
    bindings::{
        Finding,
        opentyped::linter::{
            code::{self, Declaration, Kind, Piece, Reference},
            files::{self, Place},
            packages::Package,
        },
    },
    finding::Result,
    known::Known,
    package::Manifest,
};

/// One, whatever is in it.
#[derive(Clone, Copy, Debug)]
pub struct File<'a> {
    /// From the root.
    pub path: &'a str,
    pub(crate) known: &'a Known,
}

/// What it is.
impl File<'_> {
    /// Whether the repository has it: one that the spec ignores too.
    #[must_use]
    pub fn exists(self) -> bool {
        files::exists(self.path)
    }

    /// Whether a language of the spec has it: of another there is nothing to ask but its text.
    #[must_use]
    pub fn is_code(self) -> bool {
        files::is_known(self.path)
    }

    /// What is in it, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(self) -> Result<Option<String>> {
        match fs::read_to_string(Path::new("/").join(self.path)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{}: {error}", self.path)),
        }
    }

    /// The layers it is in, outermost first.
    #[must_use]
    pub fn places(self) -> Vec<Place> {
        self.known.places(self.path)
    }

    /// Something wrong in it.
    #[must_use]
    pub fn finding(self, line: impl Into<Option<u32>>, message: impl Into<String>) -> Finding {
        Finding::new(self.path, line, message)
    }
}

/// What it says, when it is code. Test code is left out.
impl File<'_> {
    /// What it declares, itself first, in its order.
    #[must_use]
    pub fn declarations(self) -> Vec<Declaration> {
        code::declarations(self.path)
    }

    /// Its code, in its order: the same tree in every language.
    #[must_use]
    pub fn pieces(self) -> Vec<Piece> {
        code::pieces(self.path)
    }

    /// What it names.
    #[must_use]
    pub fn references(self) -> Vec<Reference> {
        code::references(self.path)
    }

    /// Whether its language says each `kind` there is by its syntax alone. Where it does not, none found is
    /// not none there.
    ///
    /// # Errors
    ///
    /// With what to tell who asked for a count of them.
    pub fn tells(self, kind: Kind) -> Result<()> {
        let word = kind.word();
        code::tells(self.path, kind).then_some(()).ok_or_else(|| {
            let path = self.path;
            format!("the language of {path} does not say each {word} there is: give a `path`")
        })
    }
}

/// What it has to do with packages.
impl<'a> File<'a> {
    /// The package it is in, when a manifest above it says.
    #[must_use]
    pub fn package(self) -> Option<Package> {
        self.known.package(self.path)
    }

    /// Whether what it declares could be in `other`: they are of one package, or both of none, and so of the
    /// one project there is; and where there are layers, in the same.
    #[must_use]
    pub fn is_with(self, other: File) -> bool {
        let package = |file: File| file.package().map(|package| package.manifest);
        let place = |file: File| file.places().pop().map(|place| place.instance);
        place(self) == place(other) && package(self) == package(other)
    }

    /// What it says as a manifest: nothing, when it is none.
    #[must_use]
    pub const fn manifest(self) -> Manifest<'a> {
        Manifest { path: self.path }
    }
}
