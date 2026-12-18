use std::fmt::{self, Display, Formatter};

use arch::Report;
use serde::{Serialize, Serializer};

use crate::{
    add::Addition, catalog, check, describe::Description, gaps::Gaps, overview::Overview,
    place::Placement,
};

/// What a command gives back: what it says, and as JSON its own data, where it has some.
#[derive(Debug)]
pub enum Answer {
    /// What was done, in words.
    Message(String),
    /// What a check found.
    Report(Report),
    /// The whole project at once.
    Overview(Overview),
    /// What is left to describe.
    Gaps(Gaps),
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
    /// Whether it is a check that found something new: what a person's exit code says.
    #[must_use]
    pub const fn has_findings(&self) -> bool {
        matches!(self, Self::Report(report) if !report.findings.is_empty())
    }
}

impl Display for Answer {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Message(text) => f.write_str(text),
            Self::Report(report) => check::write(f, report),
            Self::Overview(overview) => overview.fmt(f),
            Self::Gaps(gaps) => gaps.fmt(f),
            Self::Placement(placement) => placement.fmt(f),
            Self::Catalog(lines) => lines.iter().try_for_each(|line| writeln!(f, "{line}")),
            Self::Descriptions(all) => all.iter().try_for_each(|one| write!(f, "{one}")),
            Self::Addition(addition) => addition.fmt(f),
        }
    }
}

/// What it gives back: its own data, where it has some, and else what it says.
impl Serialize for Answer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Report(report) => report.serialize(serializer),
            Self::Placement(placement) => placement.serialize(serializer),
            Self::Catalog(lines) => lines.serialize(serializer),
            Self::Descriptions(all) => all.serialize(serializer),
            Self::Addition(addition) => addition.serialize(serializer),
            Self::Message(_) | Self::Overview(_) | Self::Gaps(_) => serializer.collect_str(self),
        }
    }
}
