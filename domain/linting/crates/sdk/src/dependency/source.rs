use crate::{Path, bindings::opentyped::linter::packages};

/// Where a dependency is taken from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Where packages are published.
    Registry,
    /// The package of this project that has its name, whatever its version.
    Project,
    /// One worked on together with this one, when it has its name and a version that fits; published when
    /// none has.
    Workspace,
    /// A directory of the repository.
    Directory(Path),
    /// A repository or a file elsewhere, by its address.
    Address(String),
    /// Where the workspace this one inherits from says, which calls it so.
    Inherited(String),
    /// Nowhere that is known.
    Unknown,
}

impl From<packages::Source> for Source {
    fn from(source: packages::Source) -> Self {
        match source {
            packages::Source::Registry => Self::Registry,
            packages::Source::Project => Self::Project,
            packages::Source::Together => Self::Workspace,
            packages::Source::Directory(path) => Self::Directory(Path::from(path)),
            packages::Source::Address(address) => Self::Address(address),
            packages::Source::Inherited(name) => Self::Inherited(name),
            packages::Source::Unknown => Self::Unknown,
        }
    }
}
