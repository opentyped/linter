/// What a package needs another for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// To be what it is.
    Use,
    /// To be built.
    Build,
    /// Who takes the package has to have it: these are versions that will do, and none is taken.
    Peer,
    /// To be tested and worked on: who takes the package does not take this.
    Development,
    /// For nothing of its own: what it needs needs it. Code can name it all the same.
    Indirect,
}
