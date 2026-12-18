use crate::Path;

/// Where a dependency's package is taken from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Where packages are published.
    Registry,
    /// The package of its workspace that has its name, whatever its version.
    Member,
    /// The package of its workspace that has its name, where the workspace's linking takes it;
    /// the registry where none does.
    Linked,
    /// This directory.
    Local(Path),
    /// A repository or a file elsewhere, by its address.
    Address(String),
    /// Where the workspace its package inherits from says, which calls it so.
    Inherited(String),
}
