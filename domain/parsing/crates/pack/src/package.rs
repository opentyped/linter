mod layout;

use crate::{Layout, Package, Version, Visibility};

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
