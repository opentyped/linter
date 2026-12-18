//! What an alias file says of names it gives to paths.

mod coverage;

pub use crate::guest::bindings::opentyped::packages::aliases::{Alias, File, Location, Settings};
pub use coverage::Coverage;

impl Default for Settings {
    /// What says nothing: it extends nothing, has no aliases, and is for all below it.
    fn default() -> Self {
        Self {
            extends: Vec::new(),
            references: Vec::new(),
            base: None,
            aliases: None,
            coverage: Coverage::default(),
        }
    }
}
