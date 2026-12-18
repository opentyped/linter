pub(crate) mod map;
mod rejection;

use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow};
use spec::rule::Permission;
use wasmtime::{
    Engine, Store,
    component::{Component, Linker},
};
use wasmtime_wasi::p2::add_to_linker_sync;

use self::rejection::Rejection;
use crate::{
    contract::{Request, Rule, RulePre},
    guest::Guest,
    places::Places,
    repository::Repository,
    verdict::Verdict,
};

/// A rule's module, as the lock has it, made ready to run.
pub(crate) struct Module {
    ready: RulePre<Guest>,
    /// What the rule's line of arch.spec lets it run.
    permissions: Vec<Permission>,
}

impl Module {
    /// `rule`, of which `wasm` is the module.
    ///
    /// # Errors
    ///
    /// When it is not a rule: not a component, or not of this version's contract.
    pub(crate) fn load(engine: &Engine, rule: &spec::Rule, wasm: &[u8]) -> Result<Self> {
        let name = rule.name().to_string();
        let component = Component::new(engine, wasm).map_err(|error| told(&error));
        let component = component.with_context(|| Rejection::NotAComponent(name.clone()))?;
        let link = || -> wasmtime::Result<RulePre<Guest>> {
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            Guest::link(&mut linker)?;
            RulePre::new(linker.instantiate_pre(&component)?)
        };
        let ready = link().map_err(|error| told(&error));
        let ready = ready.with_context(|| Rejection::OtherVersion(name))?;
        Ok(Self { ready, permissions: rule.permissions().to_vec() })
    }

    /// Runs it as a guest in `repository`, its files placed by `places`, where its permissions
    /// let it run commands, and asks it `request`: what it found, and the permissions it used.
    pub(crate) fn check(
        &self,
        repository: &Arc<Repository>,
        places: &Arc<Places>,
        request: &Request,
    ) -> Result<Verdict> {
        let ask = || -> wasmtime::Result<_> {
            let guest = Guest::new(repository, places, &self.permissions)?;
            let mut store = Store::new(self.ready.engine(), guest);
            let found = self.ready.instantiate(&mut store)?.call_check(&mut store, request)?;
            Ok(found.map(|found| Verdict { found, used: store.into_data().used() }))
        };
        ask().map_err(|error| told(&error))?.map_err(|error| anyhow!(error))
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
    ask().map_err(|error| told(&error)).context(Rejection::NotARule)
}

/// `error` of the runtime told as one message, what it was in and all: under what the host
/// says of it, a person reads all of it.
fn told(error: &wasmtime::Error) -> anyhow::Error {
    anyhow!("{error:#}")
}
