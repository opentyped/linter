mod fit;
mod requirement;

use crate::Version;

impl Version {
    /// The one `text` says, without the blanks around it; none when nothing is left, or there is
    /// no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        said(text).map(Self::Said)
    }
}

impl Default for Version {
    /// None is said.
    fn default() -> Self {
        Self::Unsaid
    }
}

/// `text` without the blanks around it; none when nothing is left, or there is no text.
fn said(text: Option<&str>) -> Option<String> {
    let text = text.map(str::trim).filter(|text| !text.is_empty());
    text.map(str::to_owned)
}
