/// The part of the team's work an architect takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Changing files, one after another.
    Writing,
    /// Noting what is wrong, all at once.
    Reviewing,
    /// Summing up what the others said, last.
    Summing,
}

impl Phase {
    /// Each, in the order they come.
    pub(crate) const ORDER: [Self; 3] = [Self::Writing, Self::Reviewing, Self::Summing];
}
