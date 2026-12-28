//! The repository as a rule reads it.

use std::{cell::RefCell, collections::HashMap};

use crate::{Code, Declaration, File, Languages, Manifest, Path, contract::code};

/// The repository as a rule reads it, by path, for the whole run: what it has told of a file it tells again at
/// no cost.
#[derive(Debug, Default)]
pub struct Repository {
    files: RefCell<HashMap<Path, File>>,
}

/// One resolved use of a function or method in production code.
pub struct Usage {
    /// Whether this reference invokes the function directly.
    pub called: bool,
    /// Whether an unresolved reference might also name the function.
    pub uncertain: bool,
    /// Referenced function or method.
    pub declaration: crate::declaration::Id,
    /// Innermost declaration containing the reference.
    pub caller: crate::declaration::Id,
    /// File containing the reference.
    pub path: Path,
    /// Line containing the reference.
    pub line: crate::Line,
}

impl Repository {
    /// Resolved use sites across the repository, excluding imports and tests.
    pub fn function_uses(&self) -> impl Iterator<Item = Usage> {
        code::function_uses().into_iter().map(|site| Usage {
            called: site.called,
            uncertain: site.uncertain,
            declaration: crate::declaration::Id::new(site.declaration),
            caller: crate::declaration::Id::new(site.caller),
            path: Path::from(site.path),
            line: crate::Line::from(site.line),
        })
    }

    /// What is at `path`, any path of the repository, in the area or not.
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
