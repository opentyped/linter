//! A word a path may start with, and where it points.

use serde::Deserialize;

/// Where a path that starts with a word of its own points: `crate`, `self`, `super`.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anchor {
    /// The package's source directory; where no file is a module, what is in nothing.
    Package,
    /// The file's [`Home`](super::Home): the module or directory it is. The file's word is `here`.
    #[serde(rename = "here")]
    Home,
    /// The one above [`Self::Home`].
    Parent,
}
