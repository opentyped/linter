use std::fmt;

use serde::Deserialize;

use crate::Subject;

/// A text of an architect's file in which `{subject}` may stand.
#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct Template(String);

impl Template {
    /// It, for `subject`.
    pub(crate) fn render(&self, subject: &Subject) -> String {
        subject.fill(&self.0)
    }

    /// Whether it says nothing.
    pub(crate) fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
    }
}

/// As it is written.
impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
