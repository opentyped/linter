use std::collections::HashMap;

use anyhow::Result;
use spec::{Name, Rule};
use wasmtime::Engine;

use crate::module::Module;

/// The module of each rule, by the rule's name.
pub struct ModuleMap(HashMap<Name, Module>);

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
        let load =
            |rule: &Rule| Ok((rule.name().clone(), Module::load(engine, rule, &read(rule)?)?));
        rules.iter().map(load).collect::<Result<_>>().map(Self)
    }

    /// The module of the rule called `rule`.
    pub(crate) fn get(&self, rule: &Name) -> Option<&Module> {
        self.0.get(rule)
    }
}
