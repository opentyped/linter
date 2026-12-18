mod entry;
mod layout;
mod parent;

pub use entry::Entry;
pub use layout::Layout;
pub use parent::Parent;

use crate::{Dependency, Replacement, Version, Visibility, Workspace};

/// What a manifest says of its package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// What other manifests call it.
    pub name: Option<String>,
    /// What code of others calls it, when that is known.
    pub called: Option<String>,
    /// The version it is.
    pub version: Version,
    /// What it inherits from, when it does.
    pub inherits: Option<Parent>,
    /// The workspace it is the root of, when it is one.
    pub workspace: Option<Workspace>,
    /// Where its code is.
    pub layout: Layout,
    /// In the order written.
    pub dependencies: Vec<Dependency>,
    /// What packages its code can name.
    pub visibility: Visibility,
    /// What is taken instead, for itself and what it needs.
    pub replacements: Vec<Replacement>,
}

impl Package {
    /// One that says nothing but its `name`, by which code calls it too.
    #[must_use]
    pub fn named(name: Option<String>) -> Self {
        Self {
            called: name.clone(),
            name,
            version: Version::Unsaid,
            inherits: None,
            workspace: None,
            layout: Layout::default(),
            dependencies: Vec::new(),
            visibility: Visibility::Declared,
            replacements: Vec::new(),
        }
    }
}
