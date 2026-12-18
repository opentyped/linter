/// The version a package says it is, as written: `1.4.0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version(String);

impl Version {
    /// `text` without the blanks around it; none when nothing is left, or there is no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map(|text| Self(text.to_owned()))
    }
}

impl AsRef<str> for Version {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
