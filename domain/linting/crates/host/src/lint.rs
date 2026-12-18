use std::sync::Arc;

use anyhow::{Context as _, Result};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use spec::Check;

use crate::{
    guest::{bindings::Request, layout::Layout, modules::ModuleMap, run::Run},
    report::{Report, comments::Comments, excepts::Excepts, fault::Fault, finding::Finding},
    repository::Repository,
    trust::Trust,
};

/// Runs every check of the spec of `repository` with `modules`, as far as `trust` lets, and
/// judges what they found. Checks run at once.
///
/// # Errors
///
/// When a check fails: the first in the spec, every time.
pub fn lint(repository: &Arc<Repository>, modules: &ModuleMap, trust: Trust) -> Result<Report> {
    let spec = &repository.spec;
    let layout = Arc::new(Layout::new(spec, &repository.graph));
    let run = |check| run(check, repository, &layout, modules, trust);
    let runs: Vec<Result<Option<Run>>> = spec.checks().par_iter().map(run).collect();
    // Each is awaited, so that the failure told is the first in the spec's order.
    let runs: Vec<Option<Run>> = runs.into_iter().collect::<Result<_>>()?;
    let ran = spec.checks().iter().zip(runs).filter_map(|(check, run)| Some((check, run?)));
    let unasked = spec.rules().iter().filter(|rule| !trust.lets(rule));
    Ok(judge(repository, ran.collect(), unasked.map(|rule| rule.name().to_string()).collect()))
}

/// What the rule of `check` found and used, run as a guest in `repository`, laid out in
/// `layout`; nothing when `trust` does not let it be asked, or its layer has no file. One that
/// fails stops no other.
fn run(
    check: &Check,
    repository: &Arc<Repository>,
    layout: &Arc<Layout>,
    modules: &ModuleMap,
    trust: Trust,
) -> Result<Option<Run>> {
    let ran = || -> Result<Option<Run>> {
        let (rule, module) = (repository.spec.rules().get(check.rule()), modules.get(check.rule()));
        let (rule, module) = rule.zip(module).context("its module is not loaded")?;
        if !trust.lets(rule) {
            return Ok(None);
        }
        let request = Request::new(check, repository, layout)?;
        if request.files.is_empty() {
            return Ok(None);
        }
        module.check(repository, layout, rule.commands(), &request).map(Some)
    };
    ran().with_context(|| format!("{}: {}", check.line(), check.rule()))
}

/// What the checks that `ran` found, as the spec and comments of `repository` let it stand, and
/// what the host finds itself; `unasked` are the rules that were not.
fn judge(repository: &Repository, ran: Vec<(&Check, Run)>, unasked: Vec<String>) -> Report {
    let (spec, graph) = (&repository.spec, &repository.graph);
    let mut report = Report { unasked, ..Report::default() };
    let faults = Fault::parse_stops(graph).chain(Fault::overlaps(spec, graph));
    let faults = faults.chain(Fault::empty_layer_paths(spec, graph));
    let faults = faults.chain(Fault::unused_globs(spec, graph));
    let faults =
        faults.chain(Fault::unused_languages(spec, graph)).chain(Fault::unused_rules(spec));
    let mut faults: Vec<Fault> = faults.chain(Fault::unused_permissions(spec, &ran)).collect();
    let mut found = Vec::new();
    for (check, run) in ran {
        let mut excepts = Excepts::new(check);
        for finding in run.found.into_iter().map(|found| Finding::placed(found, check)) {
            if excepts.let_stand(&finding) {
                report.excepted.push(finding);
            } else {
                found.push(finding);
            }
        }
        faults.extend(excepts.faults());
    }
    // Before comments let findings off: one that names a rule the spec calls `parse` or `spec`
    // lets the host's off as well.
    let mut comments = Comments::new(&graph.files, spec.rules());
    for finding in faults.into_iter().map(Fault::finding).chain(found) {
        if comments.let_off(&finding) {
            report.excepted.push(finding);
        } else {
            report.findings.push(finding);
        }
    }
    let faults = comments.faults(&report.unasked).chain(Fault::excepted_code_files(spec, graph));
    report.findings.extend(faults.map(Fault::finding));
    report.findings.sort();
    report.findings.dedup();
    report
}
