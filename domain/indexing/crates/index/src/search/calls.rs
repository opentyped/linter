use std::fmt::{self, Display, Formatter};

use position::Line;
use serde::Serialize;
use store::{Declaration, Mention, Reference, reference::Target};

use super::Consumer;

/// A declaration that uses something and the location of that use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Caller {
    /// Where the use is written: a path and a line.
    pub(super) at: String,
    /// The caller's own selector, usable with `search show`.
    pub(super) target: String,
    /// What uses: its kind and name.
    pub(super) what: String,
}

impl Caller {
    /// `by`, which uses it on `line`.
    fn of(by: &Declaration, line: Line) -> Self {
        Self {
            at: format!("{}:{line}", by.path),
            target: if by.kind == graph::Kind::File { by.path.clone() } else { by.place() },
            what: format!("{} {}", by.kind, by.name),
        }
    }
}

impl From<&Reference> for Caller {
    fn from(reference: &Reference) -> Self {
        Self::of(&reference.by, reference.line)
    }
}

impl From<&Mention> for Caller {
    fn from(mention: &Mention) -> Self {
        Self::of(&mention.by, mention.line)
    }
}

impl Consumer for Caller {
    const NONE: &str = "nothing";
    const MAYBE: &str = "maybe, by the name alone:";
    const HIDES_NO_MAYBE: bool = true;
}

impl Display for Caller {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)?;
        if self.target != self.at {
            write!(f, "  target={}", self.target)?;
        }
        Ok(())
    }
}

/// What something uses, and where that is: `bank.py:1  function save`, or the package it is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Callee {
    /// Where it is declared, or the package or library it is of.
    pub(super) at: String,
    /// What it is: its kind and the name it is used by.
    pub(super) what: String,
}

impl From<&Reference> for Callee {
    fn from(reference: &Reference) -> Self {
        let name = reference.name.clone();
        let (at, what) = match &reference.target {
            Target::Declaration(of) => (of.place(), format!("{} {name}", of.kind)),
            Target::External(package) => (format!("package {package}"), name),
            Target::Library(library) => (format!("the language's own {library}"), name),
        };
        Self { at, what }
    }
}

impl Display for Callee {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)
    }
}
