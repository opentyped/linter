//! A path as a file writes it.

/// A path as written, and what it picks out of the file the path leads to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Path {
    /// As written.
    pub text: String,
    /// What an import picks out of what that leads to.
    pub member: Option<String>,
    /// Whether it is from the root, whatever has its name nearer by.
    pub rooted: bool,
}
