//! A name as code writes it: `a::b`.

/// A name as written, maybe of several parts, and what an import picks out of what it leads to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Name {
    /// As written.
    pub text: String,
    /// What an import picks out of what that leads to.
    pub member: Option<String>,
    /// Whether it is from the root, whatever has its name nearer by.
    pub rooted: bool,
}
