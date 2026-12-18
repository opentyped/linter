mod need;
mod source;
mod version;

pub use need::Need;
pub use source::Source;
pub use version::Version;

use crate::{Line, bindings::opentyped::linter::packages};

/// A package a manifest says it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The package's name, as manifests call it.
    pub name: String,
    /// What versions of it are asked for.
    pub version: Version,
    /// Why it is needed.
    pub need: Need,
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
        self.source == Source::Registry && self.need != Need::Peer
    }
}

impl From<packages::Dependency> for Dependency {
    fn from(told: packages::Dependency) -> Self {
        Self {
            name: told.package,
            version: told.version.into(),
            need: told.purpose.into(),
            optional: told.optional,
            source: told.source.into(),
            inherited: told.inherited,
            line: Line::from(told.line),
        }
    }
}
