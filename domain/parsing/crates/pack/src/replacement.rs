use crate::{Dependency, Replacement, Version};

impl Replacement {
    /// `by` in place of every version of its package, whether its own version fits or not.
    #[must_use]
    pub const fn of(by: Dependency) -> Self {
        Self { version: Version::Unsaid, when_fits: false, by }
    }
}
