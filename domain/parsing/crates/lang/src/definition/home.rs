//! The module a file's code is in, where a path that starts with nothing of its own starts.

use serde::Deserialize;

/// The module a file's code is in: where a path that starts with no root and no
/// [`Anchor`](super::Anchor) starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Home {
    /// The namespace it declares, `@namespace`, wherever it is.
    Namespace,
    /// The file's own module, which has what is in the directory of its name.
    Module,
    /// The directory it is in.
    Directory,
    /// Nothing: no file is a module. What is declared has one name in all of them, with those of
    /// what is around it and of the `@namespace`s it is in: it is known anywhere by it, as its
    /// word says.
    #[serde(rename = "anywhere")]
    Nothing,
}
