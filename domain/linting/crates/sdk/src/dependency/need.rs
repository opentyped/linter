use crate::bindings::opentyped::linter::packages::Purpose;

/// Why a package needs another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Its manifest does not say: it is as inherited, or else to be what it is.
    Unsaid,
    /// To be what it is.
    Use,
    /// To be built.
    Build,
    /// Who takes the package has to have it: these are versions that will do, and none is taken.
    Peer,
    /// To be tested and worked on: who takes the package does not take this.
    Development,
    /// For nothing of its own: it has it only through others. Code can name it all the same.
    Through,
}

impl From<Option<Purpose>> for Need {
    fn from(purpose: Option<Purpose>) -> Self {
        match purpose {
            None => Self::Unsaid,
            Some(Purpose::Use) => Self::Use,
            Some(Purpose::Build) => Self::Build,
            Some(Purpose::Peer) => Self::Peer,
            Some(Purpose::Development) => Self::Development,
            Some(Purpose::Indirect) => Self::Through,
        }
    }
}
