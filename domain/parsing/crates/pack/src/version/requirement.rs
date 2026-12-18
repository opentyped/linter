pub use crate::guest::bindings::opentyped::packages::manifests::Requirement;

impl Requirement {
    /// The one `text` says, without the blanks around it; none when nothing is left, or there is
    /// no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map(|text| Self::Said(text.to_owned()))
    }
}

impl Default for Requirement {
    /// None is said.
    fn default() -> Self {
        Self::Unsaid
    }
}
