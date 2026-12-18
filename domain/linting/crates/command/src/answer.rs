use std::fmt::{self, Display, Formatter};

use arch::Example;
use arch::{Finding, Line, Report};
use serde::Serialize;

use crate::{
    offer::{Described, Offered, Taken},
    place::Placed,
};

/// What came of it.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Answer {
    /// Something to be read.
    Text(String),
    /// What is wrong.
    Checked(Report),
    /// Where a file belongs.
    Placed(Placed),
    /// What a release has.
    Listed(Vec<Offered>),
    /// What something says of itself.
    Described(Vec<Described>),
    /// What became of the spec.
    Taken(Taken),
}

impl Answer {
    /// Whether nothing is wrong.
    #[must_use]
    pub const fn is_well(&self) -> bool {
        !matches!(self, Self::Checked(report) if !report.findings.is_empty())
    }
}

impl Display for Answer {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Text(text) => f.write_str(text),
            Self::Checked(found) => checked(f, found),
            Self::Placed(placed) => placed.fmt(f),
            Self::Listed(all) => all.iter().try_for_each(|one| {
                writeln!(f, "{:<13} {:<11} {}", one.subject.to_string(), one.name, one.is)
            }),
            Self::Described(all) => all.iter().try_for_each(|one| described(f, one)),
            Self::Taken(taken) => f.write_str(&taken.says()),
        }
    }
}

fn checked(f: &mut Formatter, found: &Report) -> fmt::Result {
    for Finding { path, line, rule, message, hint, spec } in &found.findings {
        let line = line.map(|line| format!(":{line}")).unwrap_or_default();
        writeln!(f, "{path}{line}: {message} [{rule}, arch.spec:{}]", Line::number(*spec))?;
        if let Some(hint) = hint {
            writeln!(f, "    {hint}")?;
        }
    }
    let (new, known, excepted) = (found.findings.len(), found.accepted.len(), found.excepted.len());
    writeln!(f, "{new} findings, {known} known, {excepted} excepted")?;
    if !found.unasked.is_empty() {
        writeln!(f, "not asked, as they run programs: {}", found.unasked.join(", "))?;
    }
    Ok(())
}

fn described(f: &mut Formatter, one: &Described) -> fmt::Result {
    writeln!(f, "{}", one.about)?;
    if let Some(Example { spec, findings }) = &one.example {
        let findings = findings.trim();
        writeln!(f, "\nHeld against its example:\n\n{spec}\n\nit finds:\n\n{findings}")?;
    }
    one.note.as_ref().map_or(Ok(()), |note| writeln!(f, "\n{note}"))
}
