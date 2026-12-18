use graph::File;
use spec::{Name, Rules};

use super::{allow::Allow, fault::Fault};
use crate::report::finding::Finding;

/// The `linter:allow` comments of the repository's files.
pub(crate) struct Allows<'a> {
    /// What is wrong with those that let nothing off: they name no rule, a rule arch.spec has
    /// not, or no reason.
    faults: Vec<Fault<'a>>,
    /// The others, in the order of their files and lines.
    allows: Vec<Allow<'a>>,
}

impl<'a> Allows<'a> {
    /// Those of `files`, where `rules` are the spec's.
    pub(crate) fn new(files: &'a [File], rules: &Rules) -> Self {
        let mut all = Self { faults: Vec::new(), allows: Vec::new() };
        for file in files {
            for comment in &file.allows {
                match wrong(file, comment, rules) {
                    Some(fault) => all.faults.push(fault),
                    None => all.allows.push(Allow::new(file, comment)),
                }
            }
        }
        all
    }

    /// Lets `finding` off by the first that does.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        self.allows.iter_mut().any(|allow| allow.let_off(finding))
    }

    /// What is wrong with them, once findings were let off: what is wrong with the form of each,
    /// and the rules each lets off where they find nothing, but those of `unasked`.
    pub(crate) fn faults(self, unasked: &[String]) -> Vec<Fault<'a>> {
        let idle = self.allows.iter().filter_map(|allow| allow.idle(unasked));
        self.faults.into_iter().chain(idle).collect()
    }
}

/// What is wrong with the form of `comment`, of `file`, with `rules` the spec's: then it lets
/// nothing off.
fn wrong<'a>(file: &'a File, comment: &'a graph::Allow, rules: &Rules) -> Option<Fault<'a>> {
    let unknown = comment.rules.iter().find(|name| !rules.contains(&Name::from(name.as_str())));
    if comment.rules.is_empty() {
        Some(Fault::AllowWithoutRule(file, comment))
    } else if let Some(rule) = unknown {
        Some(Fault::AllowUnknownRule(file, comment, rule))
    } else if comment.why.is_empty() {
        Some(Fault::AllowWithoutReason(file, comment))
    } else {
        None
    }
}
