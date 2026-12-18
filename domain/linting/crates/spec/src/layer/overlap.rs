use super::chain::Chain;
use crate::path::Path;

/// Two layers beside each other that both claim a file: which of them it is in, the spec does not say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlap {
    /// The file's path from the root.
    pub file: Path,
    /// The first of the two, as written.
    pub first: Chain,
    /// The second.
    pub second: Chain,
}
