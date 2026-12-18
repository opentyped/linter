//! What a path may start with.

use serde::Deserialize;

/// Where the first part of a path points.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Root {
    /// The package's source directory; where no file is a module, what is in nothing.
    Package,
    /// The module or directory the file is.
    Here,
    /// The one above [`Self::Here`].
    Parent,
}
