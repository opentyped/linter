//! How an import's text is spelled.

use serde::Deserialize;

use super::Naming;

/// How an import's text is spelled, and what it is called by where it says nothing.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spelling {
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
    pub default: Naming,
    /// What the one thing a file may export without a name is known as.
    pub nameless: Option<String>,
}
