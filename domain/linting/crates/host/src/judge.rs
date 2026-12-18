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
/// it stand, and what the host finds itself of `repository`, its files placed by `places`;
/// `unasked` are the rules that were not asked.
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
        for finding in verdict.found.into_iter().map(|found| Finding::placed(found, check)) {
            // The comments first: an except that covers only what they let off covers nothing.
            if allows.let_off(&finding) || excepts.let_stand(&finding) {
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
