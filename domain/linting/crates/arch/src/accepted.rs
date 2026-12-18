mod problem;

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Context as _, Error, bail};
use host::{Finding, Report};
use kdl::KdlDocument;
use spec::{Quoted, Stored};

use problem::Problem;

/// What its text starts with.
const HEAD: &str = "// Problems that were accepted. `linter check` tells what is new since.\n";

/// What is wrong and was accepted: a check tells what is new since.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Accepted {
    /// What was wrong: each as often as it was found.
    problems: Vec<Problem>,
}

impl Accepted {
    /// How many problems it has, each as often as it was accepted.
    #[must_use]
    pub fn len(&self) -> usize {
        self.problems.len()
    }

    /// Whether it has none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.problems.is_empty()
    }

    /// Moves the problems of `report` that were accepted to the accepted ones. One that was
    /// accepted and is gone is a finding.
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
        left.extend(gone.map(|(problem, _)| Self::gone(problem)));
        report.findings = left;
    }

    /// That `problem` was accepted, and is found no more: what is kept has to be what is there.
    fn gone(problem: &Problem) -> Finding {
        let Problem { path, message, .. } = problem;
        let message = format!("knows a problem that is gone: {path}: {message}");
        Finding::new("accepted", Self::FILE, None, message).hint("`linter forget` drops it")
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
        for block in document.nodes() {
            match block.name().value() {
                "problems" => {
                    for line in block.iter_children() {
                        accepted.problems.push(Problem::try_from(line)?);
                    }
                }
                // What each layer used, as it was kept up to 0.1.3: that is for the spec to say.
                "layers" => {}
                other => bail!("arch.accepted has no `{other}`"),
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

/// What is found, accepted as it is: each problem a rule finds, as often as it is found. What does not parse, or is
/// wrong in the spec or in what was accepted, is not: nothing was checked there. A comment that lets nothing off is not
/// either: it only has to go.
impl<'a> FromIterator<&'a Finding> for Accepted {
    fn from_iter<T: IntoIterator<Item = &'a Finding>>(iter: T) -> Self {
        let acceptable = |found: &&Finding| {
            !matches!(found.rule.as_str(), "parse" | "spec" | "allow" | "accepted")
        };
        let mut problems: Vec<Problem> =
            iter.into_iter().filter(acceptable).map(Problem::from).collect();
        problems.sort();
        Self { problems }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(message: &str, line: u32) -> Finding {
        Finding::new("each", "a.rs", Some(line.into()), message.to_owned())
    }

    #[test]
    fn what_was_accepted_is_known() -> anyhow::Result<()> {
        let seen = [found("a \"quoted\" one", 1), found("gone", 2), found("twice", 3)];
        let accepted: Accepted = seen.iter().collect();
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

    #[test]
    fn only_problems_are_read_and_layers_passed_over() {
        // What each layer used, kept up to 0.1.3, says nothing that is read: a line of it may name nothing.
        assert_eq!("layers {\n    api\n}\n".parse::<Accepted>().ok(), Some(Accepted::default()));
        // Any other block is an error, with lines or without.
        for text in ["foo {}\n", "foo\n", "foo {\n    each \"a.rs\" \"x\"\n}\n"] {
            assert!(text.parse::<Accepted>().is_err(), "{text}");
        }
    }
}
