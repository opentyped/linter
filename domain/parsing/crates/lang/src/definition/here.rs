//! What an import's path starts from, when it starts with no root.

use serde::Deserialize;

/// What an import's path starts from, when it starts with no root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Here {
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
