//! The name code calls a dependency by.

use crate::Name;

impl Name {
    /// The name, where code calls the dependency by one.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Own(name) | Self::Given(name) => Some(name),
            Self::Namespaced => None,
        }
    }
}
