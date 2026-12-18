use std::{fmt, slice};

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

    /// Whether it says nothing.
    pub(crate) fn is_blank(&self) -> bool {
        self.0.trim().is_empty()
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

/// Several, as a file lists them.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(transparent)]
pub(crate) struct Templates(Vec<Template>);

impl Templates {
    /// None.
    pub(crate) const NONE: Self = Self(Vec::new());

    /// Whether there are none.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Each, as listed.
    pub(crate) fn iter(&self) -> slice::Iter<'_, Template> {
        self.0.iter()
    }

    /// Each for `subject`, in backticks, one after another.
    pub(crate) fn render(&self, subject: &Subject) -> String {
        let all: Vec<String> = self.iter().map(|it| format!("`{}`", it.render(subject))).collect();
        all.join(", ")
    }
}

/// As they are written, one after another.
impl fmt::Display for Templates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all: Vec<String> = self.iter().map(ToString::to_string).collect();
        f.write_str(&all.join(", "))
    }
}
