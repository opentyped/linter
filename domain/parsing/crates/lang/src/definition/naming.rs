//! How an import's text gives names.

use serde::Deserialize;

use super::Bare;

/// How an import gives names.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Naming {
    /// What comes between an imported name and what is inside it; the separator if not said.
    pub(crate) member: Option<String>,
    /// What an import's own text starts with, when that has no syntax of its own: `import `.
    pub keyword: Option<String>,
    /// What comes between a path and its alias inside an import's own text.
    #[serde(default)]
    pub alias: Vec<String>,
    /// What opens, parts and closes several in one import: `a::{b, c}`.
    pub groups: Option<[char; 3]>,
    /// The last part of a path that stands for everything in what is before it, and, as an alias,
    /// for nothing.
    #[serde(default)]
    pub all: Vec<String>,
    /// What starts the arguments of a generic name: `Wallet<T>` is `Wallet`.
    pub generics: Option<String>,
    /// The last part of a path that stands for what is before it.
    pub itself: Option<String>,
    /// What an import without an alias is called.
    #[serde(default)]
    pub default: Bare,
    /// What the one thing a file may export without a name is known as.
    pub nameless: Option<String>,
}
