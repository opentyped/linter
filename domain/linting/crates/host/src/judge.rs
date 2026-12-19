//! What the host judges: what the checks found, as `linter:allow` comments and the spec's
//! excepts let it stand, and what is wrong that the host tells itself.

mod allow;
mod allows;
mod excepts;
mod fault;

use spec::rule::Check;

use self::{allow::Allow, allows::Allows, excepts::Excepts, fault::Fault};
use crate::{
    finding::Finding, places::Places, report::Report, repository::Repository, verdict::Verdict,
};

/// What the checks of `verdicts` found, as `linter:allow` comments and the spec's excepts let
/// what is not firm of it stand, and what the host finds itself of `repository`, its files placed
/// by `places`; `unasked` are the rules that were not asked.
pub(crate) fn judge(
    repository: &Repository,
    places: &Places,
    verdicts: Vec<(&Check, Verdict)>,
    unasked: Vec<String>,
) -> Report {
    let (spec, graph) = (&repository.spec, &repository.graph);
    let mut report = Report { unasked, ..Report::default() };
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
    let mut allows = Allows::default();
    let comments =
        graph.files.iter().flat_map(|file| file.comments.iter().map(move |it| (file, it)));
    for allow in comments.filter_map(|(file, comment)| Allow::read(file, comment)) {
        match allow.fault(spec.rules()) {
            Some(fault) => faults.push(fault),
            None => allows.push(allow),
        }
    }
    for (check, verdict) in verdicts {
        let mut excepts = Excepts::new(check);
        for found in verdict.found {
            let finding = Finding::placed(found, check);
            // Nothing lets off what is firm. The comments first: an except that covers only what
            // they let off covers nothing.
            if !finding.firm && (allows.let_off(&finding) || excepts.let_stand(&finding)) {
                report.excepted.push(finding);
            } else {
                report.findings.push(finding);
            }
        }
        faults.extend(excepts.idle());
    }
    faults.extend(allows.idle(&report.unasked));
    // None of what the host finds is let off.
    let faults = faults.into_iter().chain(own.into_iter().flatten());
    report.findings.extend(faults.map(Fault::finding));
    report.findings.sort();
    report.findings.dedup();
    report
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::PathBuf};

    use graph::{Comment, File, Graph};
    use position::{Line, Lines};

    use super::judge;
    use crate::{contract, places::Places, repository::Repository, verdict::Verdict};

    #[test]
    fn nothing_lets_off_what_is_firm() -> anyhow::Result<()> {
        let spec = "rule \"x\" \"x.wasm\"\nx {\n    except \"src/**\" reason=\"as it was\"\n}\n";
        let allow = "// linter:allow x -- as it was";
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
        let repository = Repository { root, spec: spec.parse()?, graph, untracked };
        let places = Places::new(&repository.spec, &repository.graph);
        let check = &repository.spec.checks()[0];
        let judged = |firm| {
            let message = "is wrong".to_owned();
            let found = contract::Finding {
                path: "src/a.rs".to_owned(),
                line: Some(2),
                message,
                hint: None,
                firm,
            };
            let verdict = Verdict { found: vec![found], used: Vec::new() };
            judge(&repository, &places, vec![(check, verdict)], Vec::new())
        };
        let is_it = |finding: &crate::finding::Finding| finding.message == "is wrong";
        let (firm, loose) = (judged(true), judged(false));
        let kept = |finding: &crate::finding::Finding| is_it(finding) && finding.firm;
        assert!(firm.excepted.is_empty() && firm.findings.iter().any(kept));
        assert!(loose.excepted.iter().any(is_it) && !loose.findings.iter().any(is_it));
        Ok(())
    }
}
