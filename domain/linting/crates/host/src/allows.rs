//! What `linter:allow` comments let off.

use graph::{Allow, File};
use spec::Rule;

use crate::{fault::Fault, finding::Finding, report::Report};

/// Lets off in `report` what the comments of `file` cover. One that names no rule, a rule not of
/// `rules`, or no reason lets nothing off; that, or a rule of it that finds nothing there, is told.
pub(crate) fn let_off(file: &File, rules: &[Rule], report: &mut Report) {
    for allow in &file.allows {
        let unknown = allow.rules.iter().find(|name| !rules.iter().any(|rule| rule.name == **name));
        let fault = match unknown {
            _ if allow.rules.is_empty() => Some(Fault::CommentWithoutRule(file, allow)),
            Some(rule) => Some(Fault::CommentUnknownRule(file, allow, rule)),
            None if allow.reason.is_empty() => Some(Fault::CommentWithoutReason(file, allow)),
            None => covered(file, allow, report)
                .map(|rule| Fault::CommentLetsOffNothing(file, allow, rule)),
        };
        report.to_fix.extend(fault.map(Fault::finding));
    }
}

/// Lets off in `report` what `allow`, a comment in `file`, covers; the first of its rules that
/// covers nothing there, and was asked.
fn covered<'a>(file: &File, allow: &'a Allow, report: &mut Report) -> Option<&'a str> {
    let about = |found: &Finding| {
        let rule = allow.rules.contains(&found.rule) && found.path == file.path;
        rule && allow.covers(found.line.map(u32::from))
    };
    let all = std::mem::take(&mut report.to_fix);
    let (covered, left): (Vec<_>, Vec<_>) = all.into_iter().partition(about);
    report.to_fix = left;
    let idle = |rule: &&String| {
        !covered.iter().any(|found| found.rule == **rule) && !report.not_asked.contains(rule)
    };
    let idle = allow.rules.iter().find(idle).map(String::as_str);
    report.let_stand.extend(covered);
    idle
}
