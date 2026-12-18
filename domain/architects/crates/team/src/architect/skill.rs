use std::fmt;

use anyhow::Result;

use crate::architect::Defect;

/// A text an architect is given whole: what it should know.
#[derive(Clone, Debug)]
pub(crate) struct Skill(String);

impl Skill {
    /// The one called `name`, whose text `text` gives.
    ///
    /// # Errors
    ///
    /// When it is not there.
    pub(crate) fn read(name: &str, text: impl Fn(&str) -> Result<String>) -> Result<Self, Defect> {
        match text(name) {
            Ok(text) => Ok(Self(text.trim().to_owned())),
            Err(error) => Err(Defect::NoSkill(name.to_owned(), error)),
        }
    }
}

impl fmt::Display for Skill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
