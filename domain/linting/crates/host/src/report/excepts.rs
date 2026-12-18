//! What the `except` globs of checks let stand.

use spec::{Check, Path};

use super::{Report, fault::Fault, finding::Finding};

/// Puts what `check` found in `report`: what its `except` globs cover is let stand, and each glob
/// that covers nothing of it is told.
pub(crate) fn let_stand(check: &Check, found: Vec<Finding>, report: &mut Report) {
    let covers = |found: &Finding| {
        check.excepts().iter().any(|except| except.patterns().holds(&Path::from(&*found.path)))
    };
    let (covered, left): (Vec<_>, Vec<_>) = found.into_iter().partition(covers);
    let paths_covered: Vec<Path> = covered.iter().map(|found| Path::from(&*found.path)).collect();
    for except in check.excepts() {
        let unused = Fault::unmatched(except.patterns(), except.line(), &paths_covered);
        report.findings.extend(unused.into_iter().map(Fault::finding));
    }
    report.findings.extend(left);
    report.excepted.extend(covered);
}
