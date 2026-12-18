//! What a module called `a.b` has of `a`.

use serde::Deserialize;

/// What a module called `a.b` has of `a`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outer {
    /// What it says: only what is in a module it is written in.
    #[default]
    Said,
    /// Nothing: it is another, and not in that.
    Nothing,
    /// All of it, before what is imported.
    All,
}
