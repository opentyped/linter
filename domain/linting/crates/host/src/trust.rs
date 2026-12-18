use spec::Rule;

/// How far who asks trusts the repository: whether rules may run its programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// They may: the rules that the spec lets run programs are asked.
    Programs,
    /// Nothing of it runs: those rules are not asked, and that is said.
    Nothing,
}

impl Trust {
    /// Whether `rule` is asked.
    pub(crate) fn asks(self, rule: &Rule) -> bool {
        self == Self::Programs || rule.run.is_empty()
    }
}
