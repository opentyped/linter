use std::collections::BTreeMap;

use host::{Finding, Findings};

/// What was seen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct View {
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
        stale(message, "`linter view` forgets it")
    }
}

impl From<&Finding> for Problem {
    fn from(found: &Finding) -> Self {
        let Finding { rule, path, message, .. } = found.clone();
        Self { rule, path, message }
    }
}

impl View {
    /// The file's name.
    pub const FILE: &str = "arch/arch.view";

    /// What there is to see where `findings` were found.
    #[must_use]
    pub fn new(findings: &Findings) -> Self {
        let all = findings.all().filter(|found| is_kept(&found.rule));
        let mut problems: Vec<Problem> = all.map(Problem::from).collect();
        problems.sort();
        Self { problems }
    }

    /// Moves the problems of `findings` that were seen before to the known ones. One that was
    /// seen and is gone is a finding: what is kept has to be what is there.
    ///
    /// What does not parse, or is wrong in the spec itself, is never known: nothing was
    /// checked there. A comment that lets nothing off is not either: it only has to go.
    pub fn know(&self, findings: &mut Findings) {
        let mut seen: BTreeMap<&Problem, usize> = BTreeMap::new();
        for problem in &self.problems {
            *seen.entry(problem).or_default() += 1;
        }
        let mut left = Vec::new();
        for found in std::mem::take(&mut findings.findings) {
            match seen.get_mut(&Problem::from(&found)).filter(|times| **times > 0) {
                Some(times) => {
                    *times -= 1;
                    findings.known.push(found);
                }
                None => left.push(found),
            }
        }
        let asked = |problem: &Problem| !findings.unasked.contains(&problem.rule);
        let gone = seen.into_iter().filter(|(problem, times)| *times > 0 && asked(problem));
        left.extend(gone.map(|(problem, _)| problem.gone()));
        findings.findings = left;
    }
}

/// Whether what `rule` says can be known, and left for later.
fn is_kept(rule: &str) -> bool {
    !matches!(rule, "parse" | "spec" | "allow")
}

/// That what is kept is not what there is.
fn stale(message: String, hint: &str) -> Finding {
    Finding {
        path: View::FILE.to_owned(),
        line: None,
        rule: "view".to_owned(),
        message,
        hint: Some(hint.to_owned()),
        spec: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(message: &str, line: u32) -> Finding {
        let (path, rule) = ("a.rs".to_owned(), "each".to_owned());
        Finding { path, line: Some(line), rule, message: message.to_owned(), hint: None, spec: 1 }
    }

    #[test]
    fn what_was_seen_is_known() -> anyhow::Result<()> {
        let mut view = View::default();
        let seen = [found("a \"quoted\" one", 1), found("gone", 2), found("twice", 3)];
        view.problems = seen.iter().map(Problem::from).collect();
        let view = View::parse(&view.text()).map(|again| {
            assert_eq!(again, view);
            again
        })?;
        let findings = vec![found("a \"quoted\" one", 9), found("twice", 3), found("twice", 4)];
        let mut findings = Findings { findings, ..Findings::default() };
        view.know(&mut findings);
        // One more of what was known twice, and one that is gone.
        assert_eq!((findings.known.len(), findings.findings.len()), (2, 2));
        assert_eq!(findings.findings[1].rule, "view");
        Ok(())
    }
}
