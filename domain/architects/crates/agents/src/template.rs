use std::fmt;

use globset::Glob;
use serde::Deserialize;

use crate::Subject;

/// A text in which `{subject}` may stand.
#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct Template(String);

impl Template {
    /// It, for `subject`.
    pub(crate) fn render(&self, subject: &Subject) -> String {
        subject.fill(&self.0)
    }

    /// It as a glob, as it is written: `{subject}` is one segment of it.
    pub(crate) fn glob(&self) -> Result<Glob, globset::Error> {
        Glob::new(&self.0)
    }
}

/// As it is written.
impl fmt::Display for Template {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
