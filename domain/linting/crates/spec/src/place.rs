use config::Level;

use crate::{name::Name, path::Path};

/// A layer a file is in, at one depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The layer's name.
    pub layer: Name,
    /// The instance the file is in, from the root: what a path of the layer matched, a directory or the file. One
    /// that is one with the directory of its stem is its stem.
    pub instance: Path,
    /// How general it is.
    pub level: Option<Level>,
}
