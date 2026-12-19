use std::fmt::{self, Display, Formatter};

use arch::catalog::{Catalog, Entry};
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

/// Each, one below the other, in columns as wide as the widest of each: its subject, its name, and what it is for.
impl Display for Lines {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let widest = |width: fn(&Line) -> usize| self.0.iter().map(width).max().unwrap_or_default();
        let (subjects, names) = (widest(|line| line.subject.len()), widest(|line| line.name.len()));
        self.0.iter().try_for_each(|Line { name, subject, summary }| {
            writeln!(f, "{subject:<subjects$}  {name:<names$}  {summary}")
        })
    }
}

impl From<&Entry> for Line {
    fn from(entry: &Entry) -> Self {
        Self { name: entry.name.clone(), subject: entry.kind.to_string(), summary: entry.summary() }
    }
}

#[cfg(test)]
mod tests {
    use super::{Line, Lines};

    #[test]
    fn its_columns_are_as_wide_as_the_widest() {
        let line = |subject: &str, name: &str| Line {
            name: name.to_owned(),
            subject: subject.to_owned(),
            summary: "what it is for".to_owned(),
        };
        let lines = Lines(vec![line("architecture", "uses"), line("code", "documented")]);
        assert_eq!(
            lines.to_string(),
            "architecture  uses        what it is for\ncode          documented  what it is for\n"
        );
    }
}
