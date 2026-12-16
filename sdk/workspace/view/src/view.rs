use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Target};
use host::{Finding, Findings, located};
use spec::{Layer, place};

/// What was seen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct View {
    /// What was wrong: each as often as it was found.
    pub problems: Vec<Problem>,
    /// What each instance of a layer uses: others, and packages from outside.
    pub layers: BTreeMap<String, BTreeSet<String>>,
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
    pub const FILE: &str = "arch.view";

    /// What there is to see in `graph`, in which `findings` were found.
    #[must_use]
    pub fn new(graph: &Graph, layers: &[Layer], findings: &Findings) -> Self {
        let all = findings.all().filter(|found| is_kept(&found.rule));
        let mut problems: Vec<Problem> = all.map(Problem::from).collect();
        problems.sort();
        Self { problems, layers: uses(graph, layers) }
    }

    /// Moves the problems of `findings` that were seen before to the known ones. One that was
    /// seen and is gone is a finding: what is kept has to be what is there.
    ///
    /// What does not parse, or is wrong in the spec itself, is never known: nothing was
    /// checked there. A comment that lets nothing off is not either: it only has to go. Nor is a layer that uses something else than when it was looked at: what
    /// is kept is read by who reviews a change.
    pub fn know(&self, now: &Self, findings: &mut Findings) {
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
        left.extend(self.changed(now));
        findings.findings = left;
    }

    /// Each layer that uses something else `now`.
    fn changed(&self, now: &Self) -> Vec<Finding> {
        let none = BTreeSet::new();
        let names: BTreeSet<&String> = self.layers.keys().chain(now.layers.keys()).collect();
        let changed = names.into_iter().filter_map(|name| {
            let of = |view: &'_ Self| view.layers.get(name).unwrap_or(&none).clone();
            let (then, now) = (of(self), of(now));
            let more = now.difference(&then).map(|it| format!("now uses `{it}`"));
            let less = then.difference(&now).map(|it| format!("no longer uses `{it}`"));
            let all: Vec<String> = more.chain(less).collect();
            let message = format!("`{name}` {}", all.join(", "));
            Some(stale(message, "look at it, and have `linter view` keep it"))
                .filter(|_| !all.is_empty())
        });
        changed.collect()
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

/// What each innermost instance of a layer uses, tests left out.
fn uses(graph: &Graph, layers: &[Layer]) -> BTreeMap<String, BTreeSet<String>> {
    let instance = |file: u32| {
        let places = place(layers, located(&graph.files[file as usize]));
        places.last().map(|place| place.instance.clone())
    };
    let mut uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for reference in graph.references.iter().filter(|reference| !reference.test) {
        let Some(from) = instance(graph.nodes[reference.from as usize].file) else { continue };
        let to = match &reference.target {
            Target::File(file) => instance(*file),
            Target::External(name) => Some(format!("package {name}")),
            // Which of them is not certain, and what is kept is.
            Target::Several(_) | Target::Unknown => None,
        };
        let others = uses.entry(from.clone()).or_default();
        others.extend(to.filter(|to| *to != from));
    }
    uses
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
        view.layers.insert("a".into(), BTreeSet::from(["b".into()]));
        let view = View::parse(&view.text()).map(|again| {
            assert_eq!(again, view);
            again
        })?;
        let findings = vec![found("a \"quoted\" one", 9), found("twice", 3), found("twice", 4)];
        let mut findings = Findings { findings, ..Findings::default() };
        view.know(&view, &mut findings);
        // One more of what was known twice, and one that is gone.
        assert_eq!((findings.known.len(), findings.findings.len()), (2, 2));
        assert_eq!(findings.findings[1].rule, "view");
        let mut findings = Findings::default();
        View { layers: view.layers.clone(), ..View::default() }
            .know(&View::default(), &mut findings);
        assert_eq!(findings.findings[0].message, "`a` no longer uses `b`");
        Ok(())
    }
}
