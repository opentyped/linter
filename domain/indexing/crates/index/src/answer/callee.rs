use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::{Target, Usage};

/// What something uses, and where that is: `bank.py:1  function save`, or the package it is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Callee {
    /// Where it is declared, or the package or library it is of.
    pub at: String,
    /// What it is: its kind and the name it is used by.
    pub what: String,
}

impl Callee {
    /// What `usage` is of, where that is known.
    pub(crate) fn of(usage: &Usage) -> Option<Self> {
        let at = match &usage.target {
            Target::Declaration(of) => {
                return Some(Self { at: of.place(), what: format!("{} {}", of.kind, usage.name) });
            }
            Target::Package(package) => format!("package {package}"),
            Target::Library(library) => format!("the language's own {library}"),
            Target::Unresolved => return None,
        };
        Some(Self { at, what: usage.name.clone() })
    }
}

impl Display for Callee {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)
    }
}
