use std::ops::Deref;

use crate::{name::Name, refusal::Refusal, rule::Rule};

/// The rules of a spec, by the names checks call them, in the order written.
#[derive(Clone, Debug, Default)]
pub struct Rules(Vec<Rule>);

impl Rules {
    /// Adds `rule`.
    ///
    /// # Errors
    ///
    /// When one of its name is there already.
    pub(crate) fn add(&mut self, rule: Rule) -> Result<(), Refusal> {
        if self.contains(rule.name()) {
            return Err(Refusal::new(
                rule.line(),
                format!("rule `{}` is declared twice", rule.name()),
            ));
        }
        self.0.push(rule);
        Ok(())
    }

    /// The one called `name`.
    #[must_use]
    pub fn get(&self, name: &Name) -> Option<&Rule> {
        self.0.iter().find(|rule| rule.name() == name)
    }

    /// Whether one is called `name`.
    #[must_use]
    pub fn contains(&self, name: &Name) -> bool {
        self.get(name).is_some()
    }
}

/// A list of rules is its rules.
impl Deref for Rules {
    type Target = [Rule];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
