//! What `linter:allow` comments let off.

use graph::{File, Suppression};
use spec::{Name, Rules};

use crate::{fault::Fault, finding::Finding, report::Report};

/// Lets off in `report` what the comments of `file` cover. One that names no rule, a rule not of
/// `rules`, or no reason lets nothing off; that, or a rule of it that finds nothing there, is told.
pub(crate) fn let_off(file: &File, rules: &Rules, report: &mut Report) {
    for allow in &file.suppressions {
        let unknown = allow.rules.iter().find(|name| !rules.contains(&Name::from(name.as_str())));
        let fault = if allow.rules.is_empty() {
            Some(Fault::CommentWithoutRule(file, allow))
        } else if let Some(rule) = unknown {
            Some(Fault::CommentUnknownRule(file, allow, rule))
        } else if allow.why.is_empty() {
            Some(Fault::CommentWithoutReason(file, allow))
        } else {
            let idle = let_off_by(file, allow, report);
            idle.map(|rule| Fault::CommentLetsOffNothing(file, allow, rule))
        };
        report.findings.extend(fault.map(Fault::finding));
    }
}

/// Lets off in `report` what `allow`, a comment in `file`, covers. Gives the first of its rules
/// that was asked and has nothing there to let off.
fn let_off_by<'a>(file: &File, allow: &'a Suppression, report: &mut Report) -> Option<&'a str> {
    let covers = |found: &Finding| {
        let named = allow.rules.contains(&found.rule) && found.path == file.path;
        named && allow.reaches(found.line.map(u32::from))
    };
    let all = std::mem::take(&mut report.findings);
    let (covered, left): (Vec<_>, Vec<_>) = all.into_iter().partition(covers);
    report.findings = left;
    let is_idle = |rule: &&String| {
        !covered.iter().any(|found| found.rule == **rule) && !report.unasked.contains(rule)
    };
    let idle = allow.rules.iter().find(is_idle).map(String::as_str);
    report.excepted.extend(covered);
    idle
}
