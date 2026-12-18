use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Context as _, Error, bail};
use host::{Finding, Report};
use kdl::{KdlDocument, KdlEntry, KdlValue};
use spec::{Quoted, Stored};

/// What its text starts with.
const HEAD: &str = "// Problems that were accepted. `linter check` tells what is new since.\n";

/// What is wrong and was accepted: a check tells what is new since.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Accepted {
    /// What was wrong: each as often as it was found.
    pub problems: Vec<Problem>,
}

/// A finding without its line: the same one after the code around it moved.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    /// The rule that says so.
    pub rule: String,
    /// Where.
    pub path: String,
    /// What is wrong.
    pub message: String,
}

impl Problem {
    fn gone(&self) -> Finding {
        let message = format!("knows a problem that is gone: {}: {}", self.path, self.message);
        stale(message, "`linter forget` drops it")
    }
}

impl From<&Finding> for Problem {
    fn from(found: &Finding) -> Self {
        let Finding { rule, path, message, .. } = found.clone();
        Self { rule, path, message }
    }
}

impl Accepted {
    /// All that `report` finds wrong, accepted.
    #[must_use]
    pub fn new(report: &Report) -> Self {
        let all = report.all().filter(|found| is_kept(&found.rule));
        let mut problems: Vec<Problem> = all.map(Problem::from).collect();
        problems.sort();
        Self { problems }
    }

    /// Moves the problems of `report` that were accepted to the accepted ones. One that was
    /// accepted and is gone is a finding: what is kept has to be what is there.
    ///
    /// What does not parse, or is wrong in the spec itself, is never known: nothing was
    /// checked there. A comment that lets nothing off is not either: it only has to go.
    pub fn know(&self, report: &mut Report) {
        let mut seen: BTreeMap<&Problem, usize> = BTreeMap::new();
        for problem in &self.problems {
            *seen.entry(problem).or_default() += 1;
        }
        let mut left = Vec::new();
        for found in std::mem::take(&mut report.findings) {
            match seen.get_mut(&Problem::from(&found)).filter(|times| **times > 0) {
                Some(times) => {
                    *times -= 1;
                    report.accepted.push(found);
                }
                None => left.push(found),
            }
        }
        let asked = |problem: &Problem| !report.unasked.contains(&problem.rule);
        let gone = seen.into_iter().filter(|(problem, times)| *times > 0 && asked(problem));
        left.extend(gone.map(|(problem, _)| problem.gone()));
        report.findings = left;
    }
}

impl Stored for Accepted {
    const FILE: &'static str = "arch/arch.accepted";
}

/// One is read from the text of an `arch.accepted`.
impl FromStr for Accepted {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let document = KdlDocument::parse(text).context("arch.accepted does not read")?;
        let mut accepted = Self::default();
        for part in document.nodes() {
            for node in part.iter_children() {
                let text = node.entries().iter().map(KdlEntry::value);
                let mut words = text.filter_map(KdlValue::as_string).map(str::to_owned);
                let first = words.next().context("arch.accepted: a line names nothing")?;
                match part.name().value() {
                    "problems" => accepted.problems.push(Problem {
                        rule: node.name().value().to_owned(),
                        path: first,
                        message: words.next().context("arch.accepted: a problem says nothing")?,
                    }),
                    // What each layer used, as it was kept up to 0.1.3: that is for the spec to say.
                    "layers" => {}
                    other => bail!("arch.accepted has no `{other}`"),
                }
            }
        }
        Ok(accepted)
    }
}

/// Its text: the same for the same accepted.
impl Display for Accepted {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{HEAD}\nproblems {{")?;
        for Problem { rule, path, message } in &self.problems {
            writeln!(f, "    {} {} {}", Quoted(rule), Quoted(path), Quoted(message))?;
        }
        writeln!(f, "}}")
    }
}

/// Whether what `rule` says can be known, and left for later.
fn is_kept(rule: &str) -> bool {
    !matches!(rule, "parse" | "spec" | "allow")
}

/// That what is kept is not what there is.
fn stale(message: String, hint: &str) -> Finding {
    Finding::new("accepted", Accepted::FILE, None, message).hint(hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(message: &str, line: u32) -> Finding {
        Finding::new("each", "a.rs", Some(line.into()), message.to_owned())
    }

    #[test]
    fn what_was_accepted_is_known() -> anyhow::Result<()> {
        let mut accepted = Accepted::default();
        let seen = [found("a \"quoted\" one", 1), found("gone", 2), found("twice", 3)];
        accepted.problems = seen.iter().map(Problem::from).collect();
        let accepted = accepted.to_string().parse::<Accepted>().map(|again| {
            assert_eq!(again, accepted);
            again
        })?;
        let findings = vec![found("a \"quoted\" one", 9), found("twice", 3), found("twice", 4)];
        let mut report = Report { findings, ..Report::default() };
        accepted.know(&mut report);
        // One more of what was known twice, and one that is gone.
        assert_eq!((report.accepted.len(), report.findings.len()), (2, 2));
        assert_eq!(report.findings[1].rule, "accepted");
        Ok(())
    }
}
