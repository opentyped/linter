//! What a module written inside another has of it.

use serde::Deserialize;

/// What a module written inside another has of it: `a.b` of `a`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nesting {
    /// What it says: only what is in a module it is written in.
    #[default]
    Said,
    /// Nothing: it is another, and not in that.
    Nothing,
    /// All of it, before what is imported.
    All,
}
