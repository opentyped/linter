use std::{
    fmt::{self, Display, Formatter},
    sync::Arc,
};

use anyhow::{Context as _, Result, anyhow};
use spec::{layer::Places, rule::Permission};
use wasmtime::{Engine, Store, component::Linker};
use wasmtime_wasi::p2::add_to_linker_sync;

use crate::{
    contract::{Request, Rule, RulePre, TargetsPre},
    guest::Guest,
    repository::Repository,
    verdict::Verdict,
};

/// A rule's module, as the lock has it, made ready to run.
pub(crate) struct Module {
    ready: RulePre<Guest>,
    targets: Option<TargetsPre<Guest>>,
    /// What the rule's line of stopslop.spec lets it run.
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
        let component =
            wasm::runtime::compile_component(engine, wasm).map_err(|error| told(&error));
        let component = component.with_context(|| Rejection::NotAComponent(name.clone()))?;
        let link = || -> wasmtime::Result<_> {
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            Guest::link(&mut linker)?;
            let pre = linker.instantiate_pre(&component)?;
            let ready = RulePre::new(pre.clone())?;
            let targets = component
                .component_type()
                .get_export(engine, "check-with-targets")
                .map(|_| TargetsPre::new(pre))
                .transpose()?;
            Ok((ready, targets))
        };
        let ready = link().map_err(|error| told(&error));
        let (ready, targets) = ready.with_context(|| Rejection::OtherVersion(name))?;
        Ok(Self { ready, targets, permissions: rule.permissions().to_vec() })
    }

    /// Runs it as a guest in `repository`, its files placed by `places`, where its permissions
    /// let it run commands, and asks it `request`: what it found, and the permissions it used.
    pub(crate) fn check(
        &self,
        repository: &Arc<Repository>,
        places: &Arc<Places>,
        request: &Request,
        scoped: bool,
    ) -> Result<Result<Verdict, String>> {
        let ask = || -> wasmtime::Result<_> {
            let guest = Guest::new(repository, places, &self.permissions)?;
            let mut store = Store::new(self.ready.engine(), guest);
            let found = if scoped && let Some(targets) = &self.targets {
                targets.instantiate(&mut store)?.call_check_with_targets(&mut store, request)?
            } else {
                self.ready
                    .instantiate(&mut store)?
                    .call_check(&mut store, request)?
                    .map(|list| list.into_iter().map(Into::into).collect())
            };
            Ok(found.map(|found| Verdict { found, used: store.into_data().used() }))
        };
        ask().map_err(|error| told(&error))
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
        let component = wasm::runtime::compile_component(engine, wasm)?;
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

/// Why a module is not run.
#[derive(Debug)]
pub(crate) enum Rejection {
    /// It is not a rule: what it says of itself cannot be asked.
    NotARule,
    /// The module of the rule is no component.
    NotAComponent(String),
    /// The module of the rule was built for another version of Stopslop.
    OtherVersion(String),
}

impl Display for Rejection {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::NotARule => write!(f, "is not a rule"),
            Self::NotAComponent(rule) => write!(f, "loading rule `{rule}`"),
            Self::OtherVersion(rule) => write!(
                f,
                "rule `{rule}` was built for another version of Stopslop: `stopslop upgrade` \
                 takes this one's, and one of your own has to be built again"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use spec::Spec;
    use wasmtime::Engine;
    use wit_component::{ComponentEncoder, IndexType, StringEncoding};
    use wit_parser::{ManglingAndAbi, Resolve};

    use super::Module;

    /// The contract, as rules are built from it.
    const CONTRACT: &str = include_str!("../../../rule.wit");

    /// Loads a rule that does nothing, built for `contract`.
    fn load(contract: &str) -> Result<Module> {
        let mut resolve = Resolve::default();
        let package = resolve.push_str("rule.wit", contract)?;
        let world = resolve.select_world(&[package], Some("rule"))?;
        let mut core = wit_component::dummy_module(
            &resolve,
            world,
            ManglingAndAbi::Standard32,
            IndexType::I32,
        );
        wit_component::embed_component_metadata(
            &mut core,
            &resolve,
            world,
            StringEncoding::UTF8,
            false,
        )?;
        let wasm = ComponentEncoder::default().module(&core)?.validate(true).encode()?;
        let spec: Spec = r#"rule "nothing" "nothing.wasm""#.parse()?;
        Module::load(&Engine::default(), &spec.rules()[0], &wasm)
    }

    #[test]
    fn a_rule_built_for_this_contract_loads() -> Result<()> {
        load(CONTRACT)?;
        Ok(())
    }

    #[test]
    fn a_rule_built_for_another_version_is_refused_as_such() {
        // Rules built before its records were renamed: they ask for what is no longer there.
        let (this, rest) = CONTRACT.split_once('\n').unwrap();
        let before = "package opentyped:linter@0.2.0;";
        assert_ne!(this, before);
        let old = format!("{before}\n{rest}");
        let error = format!("{:#}", load(&old).err().unwrap());
        let said = "rule `nothing` was built for another version of Stopslop";
        assert!(error.starts_with(said), "{error}");
    }
}
