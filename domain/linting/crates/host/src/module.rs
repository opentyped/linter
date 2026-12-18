use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow};
use wasmtime::{
    Engine, Store,
    component::{Component, Linker},
};
use wasmtime_wasi::p2::add_to_linker_sync;

use crate::{
    bindings::{Request, Rule, RulePre},
    guest::Guest,
    outcome::Ran,
    rejection::Rejection,
    repository::Repository,
};

/// A rule's module, as the lock has it, made ready to run.
pub(crate) struct Module(RulePre<Guest>);

impl Module {
    /// The rule called `rule`, of which `wasm` is the module.
    ///
    /// # Errors
    ///
    /// When it is not a rule: not a component, or not of this version's contract.
    pub(crate) fn load(engine: &Engine, rule: &str, wasm: &[u8]) -> Result<Self> {
        let component = Component::new(engine, wasm).map_err(|error| anyhow!("{error:#}"));
        let component = component.with_context(|| Rejection::NotAComponent(rule.to_owned()))?;
        let link = || -> wasmtime::Result<RulePre<Guest>> {
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            Guest::link(&mut linker)?;
            RulePre::new(linker.instantiate_pre(&component)?)
        };
        let ready = link().map_err(|error| anyhow!("{error:#}"));
        Ok(Self(ready.with_context(|| Rejection::OtherVersion(rule.to_owned()))?))
    }

    /// Runs it as a guest of `repository`, on `request`, where `permissions` let it run
    /// commands: what it found, and the permissions it used.
    pub(crate) fn check(
        &self,
        repository: &Arc<Repository>,
        permissions: &[String],
        request: &Request,
    ) -> Result<Ran> {
        let run = || -> wasmtime::Result<_> {
            let mut store = Store::new(self.0.engine(), Guest::new(repository, permissions)?);
            let found = self.0.instantiate(&mut store)?.call_check(&mut store, request)?;
            Ok(found.map(|found| Ran { found, used: store.into_data().used() }))
        };
        run().map_err(|error| anyhow!("{error:#}"))?.map_err(|error| anyhow!(error))
    }
}

/// What the rule that is `wasm` says of itself. It is given nothing of any repository, and
/// reaches nothing.
///
/// # Errors
///
/// When it is not a rule.
pub fn describe(engine: &Engine, wasm: &[u8]) -> Result<String> {
    let ask = || -> wasmtime::Result<String> {
        let component = Component::new(engine, wasm)?;
        let mut linker = Linker::new(engine);
        linker.define_unknown_imports_as_traps(&component)?;
        let mut store = Store::new(engine, ());
        Rule::instantiate(&mut store, &component, &linker)?.call_about(&mut store)
    };
    ask().map_err(|error| anyhow!("{error:#}")).context(Rejection::NotARule)
}
