use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Target};
use host::{Finding, Findings};
use spec::{Layer, place};

/// What was seen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct View {
    /// What was wrong: each as often as it was found.
    pub problems: Vec<Problem>,
    /// What each instance of a layer uses: others, and packages from outside.
    pub layers: BTreeMap<String, BTreeSet<String>>,
    /// The files that belong together, under what is named most in them.
    pub clusters: BTreeMap<String, Vec<String>>,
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
        Finding {
            path: View::FILE.to_owned(),
            line: None,
            rule: "view".to_owned(),
            message: format!("knows a problem that is gone: {}: {}", self.path, self.message),
            hint: Some("`linter view` forgets it".to_owned()),
            spec: 0,
        }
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
        let mut problems: Vec<Problem> = findings.all().map(Problem::from).collect();
        problems.sort();
        let clusters = graph.clusters().into_iter().map(|cluster| {
            let mut files: Vec<String> = cluster.files.iter().map(|&path| path.into()).collect();
            files.sort();
            (cluster.name, files)
        });
        let mut view = Self { problems, clusters: BTreeMap::new(), layers: uses(graph, layers) };
        for (name, files) in clusters {
            view.clusters.entry(name).or_default().extend(files);
        }
        view
    }

    /// Moves the problems of `findings` that were seen before to the known ones. One that was
    /// seen and is gone is a finding: what is kept has to be what is there.
    ///
    /// What does not parse, or is wrong in the spec itself, is never known: nothing was
    /// checked there.
    pub fn know(&self, findings: &mut Findings) {
        let mut seen: BTreeMap<&Problem, usize> = BTreeMap::new();
        for problem in &self.problems {
            *seen.entry(problem).or_default() += 1;
        }
        let mut left = Vec::new();
        for found in std::mem::take(&mut findings.findings) {
            let checked = !matches!(found.rule.as_str(), "parse" | "spec");
            match seen.get_mut(&Problem::from(&found)).filter(|times| **times > 0 && checked) {
                Some(times) => {
                    *times -= 1;
                    findings.known.push(found);
                }
                None => left.push(found),
            }
        }
        let gone = seen.into_iter().filter(|(_, times)| *times > 0);
        left.extend(gone.map(|(problem, _)| problem.gone()));
        findings.findings = left;
    }
}

/// What each innermost instance of a layer uses, tests left out.
fn uses(graph: &Graph, layers: &[Layer]) -> BTreeMap<String, BTreeSet<String>> {
    let instance = |file: u32| {
        let places = place(layers, &graph.files[file as usize].path);
        places.last().map(|place| place.instance.clone())
    };
    let mut uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for reference in graph.references.iter().filter(|reference| !reference.test) {
        let Some(from) = instance(graph.nodes[reference.from as usize].file) else { continue };
        let to = match &reference.target {
            Target::File(file) => instance(*file),
            Target::External(name) => Some(format!("package {name}")),
            Target::Unknown => None,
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
        view.clusters.insert("One Other".into(), vec!["a.rs".into()]);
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
