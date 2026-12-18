use std::collections::HashMap;

use anyhow::Result;
use spec::{Name, Rule};
use wasmtime::Engine;

use super::module::Module;

/// The module of each rule, by the rule's name.
pub struct ModuleMap(HashMap<String, Module>);

impl ModuleMap {
    /// The modules of `rules`, each read by `read`.
    ///
    /// # Errors
    ///
    /// When one cannot be read, or is no rule: the first.
    pub fn load(
        engine: &Engine,
        rules: &[Rule],
        read: impl Fn(&Rule) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        let load = |rule: &Rule| {
            let name = rule.name().as_str();
            Ok((name.to_owned(), Module::load(engine, name, &read(rule)?)?))
        };
        rules.iter().map(load).collect::<Result<_>>().map(Self)
    }

    /// The module of the rule called `rule`.
    pub(crate) fn get(&self, rule: &Name) -> Option<&Module> {
        self.0.get(rule.as_str())
    }
}
