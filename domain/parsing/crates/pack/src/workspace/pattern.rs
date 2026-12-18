pub use crate::guest::bindings::opentyped::packages::manifests::Pattern;

impl Pattern {
    /// `text` as a manager writes one: one after `!` leaves out.
    #[must_use]
    pub fn written(text: &str) -> Self {
        text.strip_prefix('!')
            .map_or_else(|| Self::Include(text.to_owned()), |glob| Self::Exclude(glob.to_owned()))
    }
}
