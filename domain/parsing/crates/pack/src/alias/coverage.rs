pub use crate::guest::bindings::opentyped::packages::aliases::Coverage;

impl Default for Coverage {
    /// All that is below the alias file, as when it says neither which files nor which globs.
    fn default() -> Self {
        Self { files: None, include: None, exclude: None }
    }
}
