//! A file of the project.

use std::{fs, io::ErrorKind, path::Path};

use crate::{
    Path as RepositoryPath, Refusal,
    bindings::opentyped::linter::{
        code::{self, Declaration, Kind, Piece, Reference},
        files::{self, Place as Instance},
        packages::Package,
    },
    known::Known,
    package::Manifest,
};

/// One, whatever is in it.
#[derive(Clone, Copy, Debug)]
pub struct File<'a> {
    /// From the root.
    pub path: &'a RepositoryPath,
    pub(crate) known: &'a Known,
}

/// What it is.
impl File<'_> {
    /// Whether the repository has it: one that the spec ignores too.
    #[must_use]
    pub fn exists(self) -> bool {
        files::exists(self.path.text())
    }

    /// Whether a language of the spec has it: of another there is nothing to ask but its text.
    #[must_use]
    pub fn is_code(self) -> bool {
        files::is_known(self.path.text())
    }

    /// What it is one module with: its directory, where its language has all files of one be that; itself
    /// otherwise.
    #[must_use]
    pub fn unit(self) -> String {
        files::unit(self.path.text())
    }

    /// What is in it, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(self) -> Result<Option<String>, Refusal> {
        match fs::read_to_string(Path::new("/").join(self.path.text())) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{}: {error}", self.path).into()),
        }
    }

    /// The layers it is in, outermost first.
    #[must_use]
    pub fn places(self) -> Vec<Instance> {
        self.known.places(self.path.text())
    }
}

/// What it says, when it is code. Test code is left out.
impl File<'_> {
    /// What it declares, itself first, in its order.
    #[must_use]
    pub fn declarations(self) -> Vec<Declaration> {
        code::declarations(self.path.text())
    }

    /// Its code, in its order: the same tree in every language.
    #[must_use]
    pub fn pieces(self) -> Vec<Piece> {
        code::pieces(self.path.text())
    }

    /// What it names.
    #[must_use]
    pub fn references(self) -> Vec<Reference> {
        code::references(self.path.text())
    }

    /// Whether its language says each `kind` there is by its syntax alone. Where it does not, none found is
    /// not none there.
    ///
    /// # Errors
    ///
    /// With what to tell who asked for a count of them.
    pub fn tells(self, kind: Kind) -> Result<(), Refusal> {
        let word = kind.word();
        code::tells(self.path.text(), kind).then_some(()).ok_or_else(|| {
            let path = self.path;
            format!("the language of {path} does not say each {word} there is: give a `path`")
                .into()
        })
    }
}

/// What it has to do with packages.
impl<'a> File<'a> {
    /// The package it is in, when a manifest above it says.
    #[must_use]
    pub fn package(self) -> Option<Package> {
        self.known.package(self.path.text())
    }

    /// What it says as a manifest: nothing, when it is none.
    #[must_use]
    pub fn manifest(self) -> Manifest<'a> {
        Manifest { path: self.path.text() }
    }
}
