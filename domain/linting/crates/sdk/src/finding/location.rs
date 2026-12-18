use crate::{Line, Path};

/// Where a finding is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Location {
    /// The spec itself: the linter gives it the line that asked.
    Spec,
    /// A file or a directory, and the line when it is about one.
    At(Path, Option<Line>),
}
