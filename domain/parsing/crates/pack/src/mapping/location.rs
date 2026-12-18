use crate::Path;

/// Where a path a names file writes is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    /// From the directory of the file that writes it.
    File(Path),
    /// From the directory of the file that extends that one, and asks.
    Asker(Path),
}
