//! What a file says of names it gives to paths.

mod coverage;

#[doc(inline)]
pub use crate::module::bindings::opentyped::packages::mappings::{
    Alias, Coverage, File, Location, Mapping,
};

impl Default for Mapping {
    /// One that says nothing: it extends nothing, has no aliases, and is for all below it.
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
