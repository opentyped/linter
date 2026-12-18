//! What the `except` globs of checks let stand.

use graph::Graph;
use spec::{Check, Path, Spec};

use crate::{fault::Fault, finding::Finding, report::Report};

/// Puts what `check` found in `report`: what its `except` globs cover is let stand, and each glob
/// that covers nothing of it is told.
pub(crate) fn let_stand(check: &Check, found: Vec<Finding>, report: &mut Report) {
    let covers = |found: &Finding| {
        check.except.iter().any(|paths| paths.patterns.holds(&Path::from(&*found.path)))
    };
    let (covered, left): (Vec<_>, Vec<_>) = found.into_iter().partition(covers);
    let paths_covered: Vec<Path> = covered.iter().map(|found| Path::from(&*found.path)).collect();
    for paths in &check.except {
        let unused = Fault::unused_globs(paths, &paths_covered);
        report.findings.extend(unused.into_iter().map(Fault::finding));
    }
    report.findings.extend(left);
    report.excepted.extend(covered);
}

/// The `except` globs of `spec` that name a code file of `graph`, which can say so itself.
pub(crate) fn code_files<'a>(spec: &'a Spec, graph: &'a Graph) -> impl Iterator<Item = Fault<'a>> {
    let code = graph.files.iter().filter(|file| file.language.is_some());
    code.flat_map(move |file| {
        let excepts = spec.checks.iter().flat_map(|check| &check.except);
        let named = excepts.filter(|paths| paths.patterns.names(&Path::from(&*file.path)));
        named.map(|paths| Fault::ExceptNamesCodeFile { paths, file: &file.path })
    })
}
