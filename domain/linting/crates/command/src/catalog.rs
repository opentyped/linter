use std::fmt::{self, Display, Formatter};

use arch::{Catalog, catalog::Entry};
use serde::Serialize;

/// The rules and languages of a release, a line each.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct Lines(Vec<Line>);

/// A rule or language of a release, on one line.
#[derive(Debug, Serialize)]
pub(crate) struct Line {
    /// What a spec calls it.
    name: String,
    /// What it is about: `language` for a language.
    subject: String,
    /// What it is for.
    #[serde(rename = "is")]
    summary: String,
}

impl From<&Catalog> for Lines {
    fn from(catalog: &Catalog) -> Self {
        Self(catalog.entries.iter().map(Line::from).collect())
    }
}

/// Each, one below the other.
impl Display for Lines {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.iter().try_for_each(|line| writeln!(f, "{line}"))
    }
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
