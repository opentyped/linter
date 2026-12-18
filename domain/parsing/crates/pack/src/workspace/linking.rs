/// When a workspace takes its own member for what another member needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linking {
    /// Where its version fits what is needed.
    WhenFits,
    /// Never: what is needed is taken from the registry.
    Never,
    /// It depends on what is not in the texts given.
    Unknown,
}
