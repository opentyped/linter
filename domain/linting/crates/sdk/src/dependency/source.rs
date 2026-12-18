use crate::{Path, contract::opentyped::linter::packages};

/// Where a dependency is taken from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Where packages are published.
    Registry,
    /// A directory of the repository.
    Directory(Path),
    /// A repository or a file elsewhere, by its address.
    Address(String),
    /// Inherited from a workspace above, which does not say where it is from.
    Inherited,
    /// A package of this project by its name, or nowhere that is known.
    Other,
}

impl From<packages::Source> for Source {
    fn from(source: packages::Source) -> Self {
        match source {
            packages::Source::Registry => Self::Registry,
            packages::Source::Directory(path) => Self::Directory(Path::from(path)),
            packages::Source::Address(address) => Self::Address(address),
            packages::Source::Inherited(_) => Self::Inherited,
            packages::Source::Project | packages::Source::Together | packages::Source::Unknown => {
                Self::Other
            }
        }
    }
}
