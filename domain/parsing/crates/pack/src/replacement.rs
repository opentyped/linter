pub use crate::guest::bindings::opentyped::packages::manifests::Replacement;

use crate::{Dependency, Version};

impl Replacement {
    /// `by` in place of every version of its package, whether its own version fits or not.
    #[must_use]
    pub const fn of(by: Dependency) -> Self {
        Self { version: Version::Unsaid, when_fits: false, by }
    }
}
