//! What an import without an alias or a group gives.

use serde::Deserialize;

/// What an import without an alias or a group gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bare {
    /// The last part of its path.
    #[default]
    Last,
    /// The first: `import a.b` is used as `a.b`.
    First,
    /// What the imported file's `@namespace` says.
    Inside,
}
