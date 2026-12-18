use crate::Path;

/// A file code gets by a name in the package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The name after the package's; empty for the package itself. `*` is any text, once: the
    /// name that says most is meant.
    pub name: String,
    /// `*` is that text. One name may have several, by who asks: the first that is there says
    /// what is in it. Empty when nothing is offered by that name.
    pub path: Path,
}
