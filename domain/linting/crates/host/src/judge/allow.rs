use std::collections::BTreeSet;

use graph::File;
use spec::{Name, Rules};

use super::fault::Fault;
use crate::report::finding::Finding;

/// A `linter:allow` comment of a file, as it lets findings off: with the rules it names that
/// have let one off.
pub(crate) struct Allow<'a> {
    file: &'a File,
    comment: &'a graph::Allow,
    reached: BTreeSet<&'a str>,
}

impl<'a> Allow<'a> {
    /// `comment`, of `file`, where `rules` are the spec's; what is wrong with its form when it
    /// names no rule, one of no `rules`, or no reason: then it lets nothing off.
    pub(crate) fn new(
        file: &'a File,
        comment: &'a graph::Allow,
        rules: &Rules,
    ) -> Result<Self, Fault<'a>> {
        let unknown = comment.rules.iter().find(|name| !rules.contains(&Name::from(name.as_str())));
        if comment.rules.is_empty() {
            Err(Fault::AllowWithoutRule(file, comment))
        } else if let Some(rule) = unknown {
            Err(Fault::AllowUnknownRule(file, comment, rule))
        } else if comment.why.is_empty() {
            Err(Fault::AllowWithoutReason(file, comment))
        } else {
            Ok(Self { file, comment, reached: BTreeSet::new() })
        }
    }

    /// Lets `finding` off when it is in its file, of a rule it names, and on its lines.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        let here =
            finding.path == self.file.path && self.comment.reaches(finding.line.map(u32::from));
        let named = self.comment.rules.iter().find(|rule| **rule == finding.rule);
        let Some(rule) = named.filter(|_| here) else { return false };
        self.reached.insert(rule);
        true
    }

    /// That it lets off a rule which found nothing in its reach: the first such of its rules,
    /// but for those of `unasked`, which were not asked.
    pub(crate) fn idle(&self, unasked: &[String]) -> Option<Fault<'a>> {
        let idle =
            |rule: &&String| !self.reached.contains(rule.as_str()) && !unasked.contains(rule);
        let rule = self.comment.rules.iter().find(idle)?;
        Some(Fault::AllowLetsOffNothing(self.file, self.comment, rule))
    }
}
