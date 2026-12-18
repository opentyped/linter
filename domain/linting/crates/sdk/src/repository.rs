//! The repository as a rule reads it.

mod languages;

use std::{cell::RefCell, collections::HashMap};

pub use languages::Languages;

use crate::{Code, Declaration, File, Manifest, Path, contract::opentyped::linter::code};

/// The repository as a rule reads it, by path, for the whole run: what it has told of a file it tells again at
/// no cost.
#[derive(Debug, Default)]
pub struct Repository {
    files: RefCell<HashMap<Path, File>>,
}

impl Repository {
    /// What is at `path`, any path of the repository, in the place or not.
    #[must_use]
    pub fn file(&self, path: &Path) -> File {
        let mut files = self.files.borrow_mut();
        files.entry(path.clone()).or_insert_with(|| File::told(path)).clone()
    }

    /// What the file at `path` is as code.
    #[must_use]
    pub fn code(&self, path: &Path) -> Code {
        Code::new(path)
    }

    /// What is directly in `declaration`, and, of a type, what is written for it elsewhere: an `impl` and its
    /// methods, a method with a receiver.
    #[must_use]
    pub fn members(&self, declaration: &Declaration) -> Vec<Declaration> {
        let members = code::members(declaration.id.number());
        members.into_iter().map(Declaration::from).collect()
    }

    /// What the file at `path` says as a manifest.
    #[must_use]
    pub fn manifest(&self, path: &Path) -> Manifest {
        Manifest::new(path)
    }

    /// The languages of the project.
    #[must_use]
    pub fn languages(&self) -> Languages {
        Languages::told()
    }
}
