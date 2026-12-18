use std::fmt;

/// A text an architect is given whole: what it should know.
#[derive(Clone, Debug)]
pub(crate) struct Skill(String);

impl From<&str> for Skill {
    fn from(text: &str) -> Self {
        Self(text.trim().to_owned())
    }
}

impl fmt::Display for Skill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
