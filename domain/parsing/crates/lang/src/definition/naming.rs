//! The name an import is known by where its text gives none.

use serde::Deserialize;

/// The name an import is known by where its text gives none: no alias, no group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Naming {
    /// The last part of its path.
    #[default]
    Last,
    /// The first: `import a.b` is used as `a.b`.
    First,
    /// What the imported file's `@namespace` says. The file's word is `inside`.
    #[serde(rename = "inside")]
    Declared,
}
