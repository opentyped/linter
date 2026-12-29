//! A name a file writes, of those that are looked up.

use lang::unit::Location;
use lang::{
    DeclarationId, Import, Reference,
    unit::{
        Links, Name,
        import::Binding,
        reference::{Role, Start},
    },
};

/// A name a file writes that is looked up: what its code names, or what it imports.
#[derive(Clone, Copy)]
pub(crate) enum Occurrence<'a> {
    Reference(&'a Reference),
    Import(&'a Import),
}

impl<'a> Occurrence<'a> {
    /// Those `links` has, in the order they are written: an import before what code names at
    /// the same place.
    pub(crate) fn all(links: &'a Links) -> Vec<Self> {
        let imports = links.imports.iter().map(Self::Import);
        let mut all: Vec<Self> =
            imports.chain(links.references.iter().map(Self::Reference)).collect();
        all.sort_by_key(|occurrence| occurrence.location().span.start);
        all
    }

    /// Where it is written.
    pub(crate) const fn location(self) -> Location {
        match self {
            Self::Reference(one) => one.location,
            Self::Import(one) => one.source.path,
        }
    }

    /// The declaration it is written in.
    pub(crate) const fn declaration(self) -> DeclarationId {
        match self {
            Self::Reference(one) => one.declaration,
            Self::Import(one) => one.declaration,
        }
    }

    /// What it names, as written.
    pub(crate) const fn name(self) -> &'a Name {
        match self {
            Self::Reference(one) => &one.name,
            Self::Import(one) => &one.name,
        }
    }

    /// Where looking it up starts: an import is looked up where it is.
    pub(crate) const fn start(self) -> Start {
        match self {
            Self::Reference(one) => one.start,
            Self::Import(_) => Start::Inside,
        }
    }

    /// What it stands for where it is written; an import says nothing, and is a path.
    pub(crate) const fn role(self) -> Option<Role> {
        match self {
            Self::Reference(one) => Some(one.role),
            Self::Import(_) => None,
        }
    }

    /// How many type parameters what it names has, where that tells two apart.
    pub(crate) const fn arity(self) -> Option<usize> {
        match self {
            Self::Reference(one) => one.arity,
            Self::Import(_) => None,
        }
    }

    /// Whether it is an import of everything in what it names.
    pub(crate) const fn is_open(self) -> bool {
        matches!(self, Self::Import(Import { binds: Binding::Everything(_), .. }))
    }
}
