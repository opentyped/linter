use std::fmt::{self, Display, Formatter};

use arch::Entry;
use serde::Serialize;

/// A rule or language of the release, on one line of its catalog.
#[derive(Debug, Serialize)]
pub struct Line {
    /// What a spec calls it.
    pub name: String,
    /// What it is about: `language` for a language.
    pub subject: String,
    /// What it is for.
    #[serde(rename = "is")]
    pub summary: String,
}

impl From<&Entry> for Line {
    fn from(entry: &Entry) -> Self {
        Self { name: entry.name.clone(), subject: entry.kind.to_string(), summary: entry.summary() }
    }
}

/// In columns: its subject, its name, and what it is for.
impl Display for Line {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{:<13} {:<11} {}", self.subject, self.name, self.summary)
    }
}
