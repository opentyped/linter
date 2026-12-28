//! What the host judges: what the checks found, as `stopslop:allow` comments and the spec's
//! excepts let it stand, and what is wrong that the host tells itself.

mod allow;
mod allows;
mod excepts;
mod fault;

use spec::{layer::Places, rule::Check};

use self::{allows::Allows, excepts::Excepts, fault::Fault};
use crate::{finding::Finding, report::Report, repository::Repository, verdict::Verdict};

/// Match reported violations to comments and spec exceptions. Host errors and firm findings
/// always stay visible.
pub(crate) fn judge(
    repository: &Repository,
    places: &Places,
    verdicts: Vec<(&Check, Verdict)>,
    unasked: Vec<String>,
) -> Report {
    let (spec, graph) = (&repository.spec, &repository.graph);
    let (mut allows, findings) = Allows::read(graph, spec.rules());
    let mut report = Report { findings, unasked, ..Report::default() };
    let own = [
        Fault::parse_stops(graph),
        Fault::overlaps(spec, places),
        Fault::empty_layer_paths(spec, places),
        Fault::unused_globs(spec, graph),
        Fault::unused_languages(spec, graph),
        Fault::unused_rules(spec),
        Fault::unused_permissions(spec, &verdicts),
        Fault::excepted_code_files(spec, graph),
    ];
    let mut faults = Vec::new();
    for (check, verdict) in verdicts {
        let mut excepts = Excepts::new(check);
        for found in verdict.found {
            let finding = Finding::placed(found, check);
            // A comment takes precedence over an exception in the spec.
            let matched = allows.matches(&finding);
            if !finding.firm && (matched || excepts.let_stand(&finding)) {
                report.excepted.push(finding);
            } else {
                report.findings.push(finding);
            }
        }
        faults.extend(excepts.idle());
    }
    report.findings.extend(allows.idle(&report.unasked));
    // None of what the host finds is let off.
    let faults = faults.into_iter().chain(own.into_iter().flatten());
    report.findings.extend(faults.map(Fault::finding));
    report.findings.sort();
    report.findings.dedup();
    for finding in report.findings.iter_mut().chain(&mut report.excepted) {
        if finding.line.is_some_and(|line| u32::from(line) > 0) {
            finding.revision = repository.revision(&finding.path);
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::PathBuf};

    use graph::{Comment, File, Graph, Revision};
    use position::{Line, Lines};
    use spec::Spec;

    use super::judge;
    use crate::{contract, repository::Repository, verdict::Verdict};

    #[test]
    fn revisions_only_identify_lines_with_checked_bytes() -> anyhow::Result<()> {
        let spec = "rule \"x\" \"x.wasm\"\nx\n";
        let spec_revision = Revision::of(spec.as_bytes());
        let revision = Revision::of(b"checked\n");
        let mut graph = Graph::default();
        graph.files.push(File { path: "a.rs".into(), revision: Some(revision), ..File::default() });
        graph.files.push(File { path: "b.txt".into(), ..File::default() });
        let repository = Repository {
            root: PathBuf::new(),
            spec: spec.parse()?,
            spec_revision,
            graph,
            untracked: BTreeSet::new(),
        };
        let check = &repository.spec.checks()[0];
        let issue = |path: &str, line| contract::Finding {
            path: path.into(),
            line,
            message: "issue".into(),
            hint: None,
            firm: false,
        };
        let found = vec![
            issue("a.rs", None),
            issue("a.rs", Some(0)),
            issue("a.rs", Some(1)),
            issue("b.txt", Some(1)),
            issue(Spec::FILE, None),
        ];
        let verdict = Verdict { found, used: Vec::new() };
        let report = judge(&repository, &repository.places(), vec![(check, verdict)], vec![]);
        assert_eq!(report.findings.len(), 5);
        for finding in report.findings {
            let sent = serde_json::to_value(&finding)?;
            match (finding.path.as_str(), finding.line.map(u32::from)) {
                ("a.rs", Some(1)) => assert_eq!(sent["revision"], revision.to_string()),
                (Spec::FILE, _) => assert_eq!(sent["revision"], spec_revision.to_string()),
                _ => assert!(sent.get("revision").is_none()),
            }
        }
        Ok(())
    }

    #[test]
    fn nothing_lets_off_what_is_firm() -> anyhow::Result<()> {
        let spec = "rule \"x\" \"x.wasm\"\nx {\n    except \"src/**\" reason=\"as it was\"\n}\n";
        let allow = "// stopslop:allow x -- as it was";
        let comment = Comment {
            line: Line::from(1),
            text: allow.to_owned(),
            about: Lines::one(Line::from(2)),
        };
        let mut graph = Graph::default();
        graph.files.push(File {
            path: "src/a.rs".to_owned(),
            comments: vec![comment],
            ..File::default()
        });
        let (root, untracked) = (PathBuf::new(), BTreeSet::new());
        let spec_revision = Revision::of(spec.as_bytes());
        let repository = Repository { root, spec: spec.parse()?, spec_revision, graph, untracked };
        let places = repository.places();
        let check = &repository.spec.checks()[0];
        let issue = |firm| {
            let message = "is wrong".to_owned();
            contract::Finding {
                path: "src/a.rs".to_owned(),
                line: Some(2),
                message,
                hint: None,
                firm,
            }
        };
        let judged = |found| {
            let verdict = Verdict { found, used: Vec::new() };
            judge(&repository, &places, vec![(check, verdict)], Vec::new())
        };
        let is_it = |finding: &crate::finding::Finding| finding.message == "is wrong";
        let (firm, loose) = (judged(vec![issue(true)]), judged(vec![issue(false)]));
        let kept = |finding: &crate::finding::Finding| is_it(finding) && finding.firm;
        assert!(firm.excepted.is_empty() && firm.findings.iter().any(kept));
        let diagnostic = firm.findings.iter().find(|f| f.rule == "allow");
        assert!(diagnostic.is_some_and(|f| f.message.contains("cannot suppress")));
        assert!(loose.excepted.iter().any(is_it) && !loose.findings.iter().any(is_it));
        for order in [[true, false], [false, true]] {
            let mixed = judged(order.map(issue).into());
            assert!(mixed.findings.iter().any(kept));
            assert!(mixed.excepted.iter().any(is_it));
            assert!(!mixed.findings.iter().any(|f| f.rule == "allow"));
        }
        let skipped = judge(&repository, &places, Vec::new(), vec!["x".to_owned()]);
        assert!(!skipped.findings.iter().any(|f| f.rule == "allow"));
        Ok(())
    }
}
