use crate::Requirement;

impl Requirement {
    /// The one `text` says, without the blanks around it; none when nothing is left, or there is
    /// no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        super::said(text).map(Self::Said)
    }
}

impl Default for Requirement {
    /// None is said.
    fn default() -> Self {
        Self::Unsaid
    }
}
