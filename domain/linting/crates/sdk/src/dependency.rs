//! What a package needs.

mod purpose;
mod source;

pub use purpose::Purpose;
pub use source::Source;

use crate::{Line, bindings::opentyped::linter::packages};

/// A package a manifest says it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The package's name, as manifests call it.
    pub name: String,
    /// What versions of it are asked for, as written: `^1.2`. None where it is not written, or depends on
    /// something that is not here.
    pub version: Option<String>,
    /// What it is needed for.
    pub purpose: Purpose,
    /// Whether it is there only when who takes the package asks for it, as one of its options.
    pub optional: bool,
    /// Where it is taken from.
    pub source: Source,
    /// What it is called in the workspace it was inherited from, when it was.
    pub inherited: Option<String>,
    /// Where the manifest says it.
    pub line: Line,
}

impl Dependency {
    /// Whether it is taken from where packages are published, by the version that is asked for.
    #[must_use]
    pub fn is_published(&self) -> bool {
        // What a peer may be is a range, and nothing is taken.
        self.source == Source::Registry && self.purpose != Purpose::Peer
    }
}

impl From<packages::Dependency> for Dependency {
    fn from(told: packages::Dependency) -> Self {
        Self {
            name: told.package,
            version: match told.version {
                packages::Version::Is(version) => Some(version),
                packages::Version::Unsaid | packages::Version::Unknown => None,
            },
            purpose: told.purpose.into(),
            optional: told.optional,
            source: told.source.into(),
            inherited: told.inherited,
            line: Line::from(told.line),
        }
    }
}
