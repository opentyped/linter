use std::collections::BTreeSet;

use graph::{File, Suppression};

use super::{fault::Fault, finding::Finding};

/// A `linter:allow` comment that lets findings off, with those of the rules it names that have
/// let one off.
pub(crate) struct Comment<'a> {
    file: &'a File,
    allow: &'a Suppression,
    reached: BTreeSet<&'a str>,
}

impl<'a> Comment<'a> {
    /// `allow`, a comment of `file`.
    pub(crate) fn new(file: &'a File, allow: &'a Suppression) -> Self {
        Self { file, allow, reached: BTreeSet::new() }
    }

    /// Lets `finding` off when it is in its file, of a rule it names, and on its lines.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        let here =
            finding.path == self.file.path && self.allow.reaches(finding.line.map(u32::from));
        let named = self.allow.rules.iter().find(|rule| **rule == finding.rule);
        let Some(rule) = named.filter(|_| here) else { return false };
        self.reached.insert(rule);
        true
    }

    /// That it lets off a rule which found nothing in its reach: the first such of its rules,
    /// but for those of `unasked`, which were not asked.
    pub(crate) fn idle(&self, unasked: &[String]) -> Option<Fault<'a>> {
        let idle =
            |rule: &&String| !self.reached.contains(rule.as_str()) && !unasked.contains(rule);
        let rule = self.allow.rules.iter().find(idle)?;
        Some(Fault::CommentLetsOffNothing(self.file, self.allow, rule))
    }
}
