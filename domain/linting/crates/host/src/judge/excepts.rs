use spec::{Check, Path};

use super::fault::Fault;
use crate::report::finding::Finding;

/// The `except` globs of one check, with the paths of the findings they let stand.
pub(crate) struct Excepts<'a> {
    check: &'a Check,
    covered: Vec<Path>,
}

impl<'a> Excepts<'a> {
    /// Those of `check`.
    pub(crate) fn new(check: &'a Check) -> Self {
        Self { check, covered: Vec::new() }
    }

    /// Lets `finding` stand when one of the globs matches its path.
    pub(crate) fn let_stand(&mut self, finding: &Finding) -> bool {
        let path = Path::from(&*finding.path);
        let held = self.check.excepts().iter().any(|except| except.globs().holds(&path));
        if held {
            self.covered.push(path);
        }
        held
    }

    /// The globs that let nothing stand.
    pub(crate) fn faults(self) -> Vec<Fault<'a>> {
        let excepts = self.check.excepts().iter();
        let faults =
            excepts.map(|except| Fault::unmatched(except.globs(), except.line(), &self.covered));
        faults.flatten().collect()
    }
}
