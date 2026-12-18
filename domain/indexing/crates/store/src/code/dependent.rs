use super::Declaration;

/// What depends on a declaration, and by how many uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependent {
    /// What.
    pub declaration: Declaration,
    /// By how many uses, the shortest way.
    pub depth: u32,
}
