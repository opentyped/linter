use crate::{Path, Version};

/// What a package inherits from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parent {
    /// The nearest workspace around it.
    Nearest,
    /// The package of another manifest: its workspace, and what that inherits.
    At {
        /// The manifest, or the directory it is in.
        path: Path,
        /// What the package there is called: when it is another, it is not the one.
        name: Option<String>,
        /// And its version, when that is said.
        version: Option<Version>,
    },
    /// Something that is not in the project: what it says is not known.
    Elsewhere,
}
