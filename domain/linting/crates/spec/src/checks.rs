use std::ops::Deref;

use crate::{check::Check, rules::Rules};

/// The checks of a spec, in the order written.
#[derive(Clone, Debug, Default)]
pub struct Checks(Vec<Check>);

impl Checks {
    /// Adds `check`.
    pub(crate) fn add(&mut self, check: Check) {
        self.0.push(check);
    }

    /// Those whose rule `rules` does not have.
    pub fn undeclared<'a>(&'a self, rules: &'a Rules) -> impl Iterator<Item = &'a Check> {
        self.0.iter().filter(|check| !rules.contains(check.rule()))
    }
}

/// A list of checks is its checks.
impl Deref for Checks {
    type Target = [Check];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
