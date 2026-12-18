use super::Entry;
use crate::Path;

/// Where a package's code is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// The directories its modules start in.
    pub roots: Vec<Path>,
    /// The directories where each file or directory is a program, with modules of its own.
    pub programs: Vec<Path>,
    /// The files code gets by a name.
    pub entries: Vec<Entry>,
}
