use strum::EnumIter;

/// The part of the team's work an architect takes; they come in the order they are declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter)]
pub(crate) enum Phase {
    /// Changing files, one after another.
    Writing,
    /// Noting what is wrong, all at once.
    Reviewing,
    /// Summing up what the others said, last.
    Summing,
}
