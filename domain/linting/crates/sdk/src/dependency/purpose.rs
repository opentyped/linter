use crate::contract::opentyped::linter::packages;

/// What a package needs another for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Its manifest does not say: it is as inherited, or else `Use`.
    Unsaid,
    /// For the package's own code.
    Use,
    /// Who takes the package has to have it: these are versions that will do, and none is taken.
    Peer,
    /// Anything else: to be built, to be tested and worked on, or only because what it needs needs it.
    Other,
}

impl From<Option<packages::Purpose>> for Purpose {
    fn from(purpose: Option<packages::Purpose>) -> Self {
        match purpose {
            None => Self::Unsaid,
            Some(packages::Purpose::Use) => Self::Use,
            Some(packages::Purpose::Peer) => Self::Peer,
            Some(
                packages::Purpose::Build
                | packages::Purpose::Development
                | packages::Purpose::Indirect,
            ) => Self::Other,
        }
    }
}
