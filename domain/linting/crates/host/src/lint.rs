use std::sync::Arc;

use anyhow::{Context as _, Result};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use spec::{Check, Rule};

use crate::{
    answer::Answer,
    bindings::Request,
    guest::modules::ModuleMap,
    layout::Layout,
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
    let (asked, unasked): (Vec<&Rule>, _) = spec.rules().iter().partition(|rule| trust.lets(rule));
    let is_asked = |check: &&Check| asked.iter().any(|rule| rule.name() == check.rule());
    let checks: Vec<&Check> = spec.checks().iter().filter(is_asked).collect();
    let ask = |check: &&Check| ask(check, repository, &layout, modules);
    let answers: Vec<Result<Option<Answer>>> = checks.par_iter().map(ask).collect();
    // All are collected first, so that the failure told is the first in the spec's order.
    let answers: Vec<Option<Answer>> = answers.into_iter().collect::<Result<_>>()?;
    let answered = checks.into_iter().zip(answers);
    let answered = answered.filter_map(|(check, answer)| Some((check, answer?)));
    let unasked = unasked.iter().map(|rule| rule.name().to_string()).collect();
    Ok(judge(repository, &layout, answered.collect(), unasked))
}

/// What the rule of `check` answers, run as a guest in `repository`, laid out in `layout`;
/// nothing when its layer has no file. One that fails stops no other.
fn ask(
    check: &Check,
    repository: &Arc<Repository>,
    layout: &Arc<Layout>,
    modules: &ModuleMap,
) -> Result<Option<Answer>> {
    let answer = || -> Result<Option<Answer>> {
        let module = modules.get(check.rule()).context("its module is not loaded")?;
        let request = Request::new(check, repository, layout)?;
        if request.files.is_empty() {
            return Ok(None);
        }
        module.check(repository, layout, &request).map(Some)
    };
    answer().with_context(|| format!("{}: {}", check.line(), check.rule()))
}

/// What the checks that `answered` found, as comments and the spec's excepts let it stand, and
/// what the host finds itself of `repository`, laid out in `layout`; `unasked` are the rules
/// that were not asked.
fn judge(
    repository: &Repository,
    layout: &Layout,
    answered: Vec<(&Check, Answer)>,
    unasked: Vec<String>,
) -> Report {
    let (spec, graph) = (&repository.spec, &repository.graph);
    let mut report = Report { unasked, ..Report::default() };
    let mut faults = Fault::unused_permissions(spec, &answered);
    let mut comments = Comments::new(&graph.files, spec.rules());
    for (check, answer) in answered {
        let mut excepts = Excepts::new(check);
        for finding in answer.found.into_iter().map(|found| Finding::placed(found, check)) {
            // Comments first: an except that covers only what they let off covers nothing.
            if comments.let_off(&finding) || excepts.let_stand(&finding) {
                report.excepted.push(finding);
            } else {
                report.findings.push(finding);
            }
        }
        faults.extend(excepts.faults());
    }
    faults.extend(comments.faults(&report.unasked));
    let own = [
        Fault::parse_stops(graph),
        Fault::overlaps(spec, layout),
        Fault::empty_layer_paths(spec, layout),
        Fault::unused_globs(spec, graph),
        Fault::unused_languages(spec, graph),
        Fault::unused_rules(spec),
        Fault::excepted_code_files(spec, graph),
    ];
    // Last, so that none is let off.
    let faults = faults.into_iter().chain(own.into_iter().flatten());
    report.findings.extend(faults.map(Fault::finding));
    report.findings.sort();
    report.findings.dedup();
    report
}
