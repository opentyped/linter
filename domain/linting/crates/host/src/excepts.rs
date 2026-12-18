//! What a check's `except` globs let stand.

use spec::Check;

use crate::{fault::Fault, finding::Finding, report::Report};

/// Puts what `check` found in `report`: what its `except` globs cover is let stand, and each glob
/// that covers nothing of it is told.
pub(crate) fn let_stand(check: &Check, found: Vec<Finding>, report: &mut Report) {
    let covers = |found: &Finding| check.except.iter().any(|paths| paths.has(&found.path));
    let (covered, left): (Vec<_>, Vec<_>) = found.into_iter().partition(covers);
    for paths in &check.except {
        let covered = || covered.iter().map(|found| found.path.as_str());
        report.to_fix.extend(Fault::unused_globs(paths, covered).into_iter().map(Fault::finding));
    }
    report.to_fix.extend(left);
    report.let_stand.extend(covered);
}
