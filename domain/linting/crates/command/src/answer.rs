use std::fmt::{self, Display, Formatter};

use arch::Report;
use serde::Serialize;

use crate::{add::Addition, catalog, check, describe::Description, place::Placement};

/// What came of it.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Answer {
    /// What was done, in words.
    Message(String),
    /// What a check found.
    Report(Report),
    /// Where a file is, or would be.
    Placement(Placement),
    /// The rules and languages of the release.
    Catalog(Vec<catalog::Line>),
    /// What each name asked says of itself.
    Descriptions(Vec<Description>),
    /// What `add` did to the spec.
    Addition(Addition),
}

impl Answer {
    /// Whether nothing is wrong.
    #[must_use]
    pub const fn is_well(&self) -> bool {
        !matches!(self, Self::Report(report) if !report.findings.is_empty())
    }
}

impl Display for Answer {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Message(text) => f.write_str(text),
            Self::Report(report) => check::write(f, report),
            Self::Placement(placement) => placement.fmt(f),
            Self::Catalog(lines) => lines.iter().try_for_each(|line| writeln!(f, "{line}")),
            Self::Descriptions(all) => all.iter().try_for_each(|one| write!(f, "{one}")),
            Self::Addition(addition) => addition.fmt(f),
        }
    }
}
