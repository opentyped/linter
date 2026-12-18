//! What depends on something, and how far it is.

use super::Declaration;

/// One.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependent {
    /// What.
    pub declaration: Declaration,
    /// By how many uses, the shortest way.
    pub depth: u32,
}
