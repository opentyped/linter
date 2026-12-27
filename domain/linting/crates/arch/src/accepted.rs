use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Context as _, Error, Result, bail, ensure};
use error::Kind;
use host::{Finding, Report};
use kdl::{KdlDocument, KdlNode};
use spec::{Literal, Stored};

/// What its text starts with.
const HEAD: &str = "// Problems that were accepted. `linter check` tells what is new since.\n";

/// What is wrong and was accepted: a check tells what is new since.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Accepted {
    /// What was wrong: each as often as it was found.
    problems: Vec<Problem>,
}

impl Accepted {
    /// Accepted flaws, including repeated occurrences, in stored order.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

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

    /// Settles `report` with what was accepted: each finding that takes an accepted problem, while one is left, is
    /// moved to those accepted; each accepted problem left, whose rule was asked, is a finding: it is gone. A firm
    /// finding is never accepted: the problem it takes is a finding of its own, as one that lets off what nothing
    /// lets off.
    pub(crate) fn settle(&self, report: &mut Report, source: &str) {
        let mut untaken: BTreeMap<&Problem, usize> = BTreeMap::new();
        for problem in &self.problems {
            *untaken.entry(problem).or_default() += 1;
        }
        let mut new = Vec::new();
        for found in std::mem::take(&mut report.findings) {
            match untaken.get_mut(&Problem::from(&found)).filter(|times| **times > 0) {
                Some(times) if found.firm => {
                    *times -= 1;
                    new.push(Self::firm(&found, source));
                    new.push(found);
                }
                Some(times) => {
                    *times -= 1;
                    report.accepted.push(found);
                }
                None => new.push(found),
            }
        }
        let asked = |problem: &Problem| !report.unasked.contains(&problem.rule);
        let gone = untaken.into_iter().filter(|(problem, times)| *times > 0 && asked(problem));
        new.extend(gone.map(|(problem, _)| Self::gone(problem, source)));
        report.findings = new;
    }

    /// That what `found` says was accepted, and nothing lets it off: what is kept does not hold.
    fn firm(found: &Finding, source: &str) -> Finding {
        let Finding { path, message, .. } = found;
        let message = format!("accepts a problem nothing lets off: {path}: {message}");
        Finding::new("accepted", source, None, message).hint("`linter forget` drops it")
    }

    /// That `problem` was accepted, and is found no more: what is kept has to be what is there.
    fn gone(problem: &Problem, source: &str) -> Finding {
        let Problem { path, message, .. } = problem;
        let message = format!("knows a problem that is gone: {path}: {message}");
        Finding::new("accepted", source, None, message).hint("`linter forget` drops it")
    }
}

impl Stored for Accepted {
    const FILE: &'static str = "arch/arch.accepted";
}

/// One is read from the text of an `arch.accepted`.
impl FromStr for Accepted {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let document = KdlDocument::parse(text)
            .context(Kind::FailedPrecondition.message("arch.accepted does not read"))?;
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
                _ => bail!(Kind::FailedPrecondition.message("unexpected block in arch.accepted")),
            }
        }
        Ok(accepted)
    }
}

/// Its text: the same for the same accepted.
impl Display for Accepted {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{HEAD}\nproblems {{")?;
        for problem in &self.problems {
            writeln!(f, "    {problem}")?;
        }
        writeln!(f, "}}")
    }
}

/// What is found, accepted as it is: each problem a rule finds, as often as it is found. What does not parse, or is
/// wrong in the spec, is not: nothing was checked there. A comment that lets nothing off is not either: it only has
/// to go. Nor is what is firm: nothing lets it off.
impl<'a> FromIterator<&'a Finding> for Accepted {
    fn from_iter<T: IntoIterator<Item = &'a Finding>>(iter: T) -> Self {
        let acceptable = |found: &&Finding| {
            !found.firm && !matches!(found.rule.as_str(), "parse" | "spec" | "allow")
        };
        let mut problems: Vec<Problem> =
            iter.into_iter().filter(acceptable).map(Problem::from).collect();
        problems.sort();
        Self { problems }
    }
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

impl From<&Finding> for Problem {
    fn from(found: &Finding) -> Self {
        let Finding { rule, path, message, .. } = found.clone();
        Self { rule, path, message }
    }
}

/// One is read from its line of `arch.accepted`: its rule, then its path and its message, each quoted, and nothing
/// more.
impl TryFrom<&KdlNode> for Problem {
    type Error = Error;

    fn try_from(line: &KdlNode) -> Result<Self> {
        // A value that is named, or no text, is no word of a problem.
        let entries = line.entries().iter();
        let mut words =
            entries.map(|entry| entry.value().as_string().filter(|_| entry.name().is_none()));
        let path = words
            .next()
            .flatten()
            .context(Kind::FailedPrecondition.message("arch.accepted: a line names nothing"))?;
        let message = words
            .next()
            .flatten()
            .context(Kind::FailedPrecondition.message("arch.accepted: a problem says nothing"))?;
        ensure!(
            words.next().is_none() && line.children().is_none(),
            Kind::FailedPrecondition
                .message("arch.accepted: a problem needs only a rule, path and message")
        );
        let rule = line.name().value().to_owned();
        Ok(Self { rule, path: path.to_owned(), message: message.to_owned() })
    }
}

/// Its line of `arch.accepted`, as it is read back: any text reads as it was.
impl Display for Problem {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { rule, path, message } = self;
        write!(f, "{} {} {}", Literal(rule), Literal(path), Literal(message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(message: &str, line: u32) -> Finding {
        Finding::new("each", "a.rs", Some(line.into()), message)
    }

    #[test]
    fn what_was_accepted_is_known() -> Result<()> {
        let seen = [found("a \"quoted\" one", 1), found("gone", 2), found("twice", 3)];
        let accepted: Accepted = seen.iter().collect();
        let accepted = accepted.to_string().parse::<Accepted>().map(|again| {
            assert_eq!(again, accepted);
            again
        })?;
        let findings = vec![found("a \"quoted\" one", 9), found("twice", 3), found("twice", 4)];
        let mut report = Report { findings, ..Report::default() };
        accepted.settle(&mut report, Accepted::FILE);
        // One more of what was known twice, and one that is gone.
        assert_eq!((report.accepted.len(), report.findings.len()), (2, 2));
        assert_eq!(report.findings[1].rule, "accepted");
        Ok(())
    }

    #[test]
    fn what_is_firm_is_never_accepted() -> Result<()> {
        let firm = Finding { firm: true, ..found("below", 1) };
        let accepted: Accepted = [firm.clone(), found("apart", 2)].iter().collect();
        assert_eq!(accepted.len(), 1);
        // One kept before, or written by hand, does not cover it: it is told, and so is what it is.
        let accepted: Accepted = "problems {\n    each \"a.rs\" \"below\"\n}\n".parse()?;
        let mut report = Report { findings: vec![firm], ..Report::default() };
        accepted.settle(&mut report, Accepted::FILE);
        assert!(report.accepted.is_empty());
        let told: Vec<&str> = report.findings.iter().map(|one| one.rule.as_str()).collect();
        assert_eq!(told, ["accepted", "each"]);
        Ok(())
    }

    #[test]
    fn what_a_rule_not_asked_found_is_never_gone() {
        let accepted: Accepted = [found("by a program", 1)].iter().collect();
        let mut report = Report { unasked: vec!["each".to_owned()], ..Report::default() };
        accepted.settle(&mut report, Accepted::FILE);
        assert!(report.findings.is_empty());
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

    #[test]
    fn a_line_says_a_problem_and_no_more() {
        let more = ["\"x\" \"y\"", "\"x\" 1", "1 \"x\"", "\"x\" said=\"y\"", "\"x\" { y; }"];
        for more in more {
            let text = format!("problems {{\n    each \"a.rs\" {more}\n}}\n");
            assert!(text.parse::<Accepted>().is_err(), "{text}");
        }
    }
}
