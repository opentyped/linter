use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::{Reference, reference::Target};

/// What something uses, and where that is: `bank.py:1  function save`, or the package it is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Callee {
    /// Where it is declared, or the package or library it is of.
    pub(crate) at: String,
    /// What it is: its kind and the name it is used by.
    pub(crate) what: String,
}

impl Callee {
    /// What `reference` is of, where that is known.
    pub(crate) fn of(reference: &Reference) -> Option<Self> {
        let name = reference.name.clone();
        let (at, what) = match &reference.target {
            Target::Declaration(of) => (of.place(), format!("{} {name}", of.kind)),
            Target::External(package) => (format!("package {package}"), name),
            Target::Library(library) => (format!("the language's own {library}"), name),
            Target::Unresolved => return None,
        };
        Some(Self { at, what })
    }
}

impl Display for Callee {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)
    }
}
