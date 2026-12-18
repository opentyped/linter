use std::fmt;

use crate::{Subject, architect::Template};

/// A pattern of paths: `{subject}` may stand in it, as one segment.
#[derive(Clone, Debug)]
pub(crate) struct Glob(Template);

impl Glob {
    /// It, for `subject`.
    pub(crate) fn render(&self, subject: &Subject) -> String {
        self.0.render(subject)
    }
}

/// The text, when it is a pattern of paths as it is written.
impl TryFrom<Template> for Glob {
    type Error = globset::Error;

    fn try_from(text: Template) -> Result<Self, Self::Error> {
        globset::Glob::new(&text.to_string())?;
        Ok(Self(text))
    }
}

/// As it is written.
impl fmt::Display for Glob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
