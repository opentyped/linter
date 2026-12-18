use std::sync::Arc;

use anyhow::{Result, bail};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use spec::Check;

use crate::{
    guest::{bindings::Request, layout::Layout, modules::ModuleMap},
    outcome::{Outcome, Run},
    report::{Report, allows, excepts, fault::Fault, finding::Finding},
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
    let outcome = |check| outcome(check, (repository, &layout), modules, trust);
    let outcomes = spec.checks().par_iter().map(outcome);
    let outcomes: Vec<Outcome> = outcomes.collect();
    let mut ran = Vec::new();
    for (check, outcome) in spec.checks().iter().zip(outcomes) {
        match outcome {
            Outcome::Ran(run) => ran.push((check, run)),
            Outcome::Failed(error) => return Err(error),
            Outcome::NotAsked | Outcome::Empty => {}
        }
    }
    let unasked = spec.rules().iter().filter(|rule| !trust.lets(rule));
    Ok(judge(repository, ran, unasked.map(|rule| rule.name().to_string()).collect()))
}

/// What `check` comes to. One that fails stops no other.
fn outcome(
    check: &Check,
    (repository, layout): (&Arc<Repository>, &Arc<Layout>),
    modules: &ModuleMap,
    trust: Trust,
) -> Outcome {
    let tried = || -> Result<Outcome> {
        let rule = repository.spec.rules().get(check.rule());
        if rule.is_some_and(|rule| !trust.lets(rule)) {
            return Ok(Outcome::NotAsked);
        }
        let request = Request::new(check, repository, layout)?;
        if request.files.is_empty() {
            return Ok(Outcome::Empty);
        }
        let Some((rule, module)) = rule.zip(modules.get(check.rule().as_str())) else {
            bail!("not loaded");
        };
        Ok(Outcome::Ran(module.check(repository, layout, rule.commands(), &request)?))
    };
    let failed = |error: anyhow::Error| {
        Outcome::Failed(error.context(format!("{}: {}", check.line(), check.rule())))
    };
    tried().unwrap_or_else(failed)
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
    let faults = faults.chain(Fault::unused_permissions(spec, &ran));
    // Before comments let findings off: one that names a rule the spec calls `parse` or `spec`
    // lets the host's off as well.
    report.findings.extend(faults.map(Fault::finding));
    for (check, Run { found, .. }) in ran {
        let found = found.into_iter().map(|found| Finding::placed(found, check)).collect();
        excepts::let_stand(check, found, &mut report);
    }
    for file in &graph.files {
        allows::let_off(file, spec.rules(), &mut report);
    }
    report.findings.extend(Fault::excepted_code_files(spec, graph).into_iter().map(Fault::finding));
    report.findings.sort();
    report.findings.dedup();
    report
}
