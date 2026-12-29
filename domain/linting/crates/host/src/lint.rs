use std::sync::Arc;

use anyhow::{Context as _, Result};
use error::Kind;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use spec::{Rule, layer::Places, rule::Check};

use crate::{
    Inspection, contract::Request, judge::judge, modules::ModuleMap, report::Report,
    repository::Repository, trust::Trust, verdict::Verdict,
};

/// Runs every check of the spec of `repository` with `modules`, as far as `trust` lets, and
/// judges what they found. Checks run at once.
///
/// # Errors
///
/// When a check fails: the first in the spec, every time.
pub fn lint(repository: &Arc<Repository>, modules: &ModuleMap, trust: Trust) -> Result<Report> {
    lint_rules(repository, modules, trust, repository.spec.rules())
}

/// Run selected rules against the complete repository. Host diagnostics still cover the whole spec.
///
/// # Errors
/// When a selected check fails.
pub fn lint_rules(
    repository: &Arc<Repository>,
    modules: &ModuleMap,
    trust: Trust,
    rules: &[Rule],
) -> Result<Report> {
    Ok(inspect_rules(repository, modules, trust, rules, "")?.report)
}

/// Judge complete policy groups before selecting locations and their incoming references.
///
/// # Errors
/// A check fails or its module reports a reference outside the checked file.
pub fn inspect_rules(
    repository: &Arc<Repository>,
    modules: &ModuleMap,
    trust: Trust,
    rules: &[Rule],
    scope: &str,
) -> Result<Inspection> {
    let spec = &repository.spec;
    let places = Arc::new(repository.places());
    let (asked, unasked): (Vec<&Rule>, _) = rules.iter().partition(|rule| trust.lets(rule));
    let is_asked = |check: &&Check| asked.iter().any(|rule| rule.name() == check.rule());
    let checks: Vec<&Check> = spec.checks().iter().filter(is_asked).collect();
    let ask = |check: &&Check| ask(check, repository, &places, modules, !scope.is_empty());
    let verdicts: Vec<Result<Option<Verdict>>> = checks.par_iter().map(ask).collect();
    // All are collected first, so that the failure told is the first in the spec's order.
    let verdicts: Vec<Option<Verdict>> = verdicts.into_iter().collect::<Result<_>>()?;
    let verdicts = checks.into_iter().zip(verdicts);
    let verdicts = verdicts.filter_map(|(check, verdict)| Some((check, verdict?)));
    let unasked = unasked.iter().map(|rule| rule.name().to_string()).collect();
    judge(repository, &places, verdicts.collect(), unasked, scope)
}

/// The verdict of the rule of `check`, run as a guest in `repository`, its files placed by
/// `places`; nothing when its layer has no file. One that fails stops no other.
fn ask(
    check: &Check,
    repository: &Arc<Repository>,
    places: &Arc<Places>,
    modules: &ModuleMap,
    scoped: bool,
) -> Result<Option<Verdict>> {
    let module = modules.get(check.rule()).context("its module is not loaded")?;
    let request = Request::new(check, repository, places)?;
    if request.files.is_empty() {
        return Ok(None);
    }
    // Only the rule's explicit refusal is public. Keep runtime traps private.
    let location = || format!("{}: {}", check.line(), check.rule());
    let result = module.check(repository, places, &request, scoped).with_context(location)?;
    Ok(Some(
        result.map_err(|message| {
            Kind::InvalidArgument.message(format!("{}: {message}", location()))
        })?,
    ))
}
