/// The versions a dependency takes, as written: `^1.2`, `>=1, <2`. A pack compares a version
/// with it, by its manager's rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range(String);

impl Range {
    /// `text` without the blanks around it; none when nothing is left, or there is no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map(|text| Self(text.to_owned()))
    }
}

impl AsRef<str> for Range {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
