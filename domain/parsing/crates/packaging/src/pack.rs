//! The module that knows one package manager's files.

use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow, ensure};
use lang::{Language, definition::Packaging};
use wasmtime::{
    Engine, Store,
    component::{Component, InstancePre, Linker, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView, p2::add_to_linker_sync};

use crate::{
    contract::{
        self, PACKAGER,
        aliaser::{Aliaser, AliaserPre},
        aliases::Settings,
        manifests::{Fit, Manifest},
        packager::{Packager, PackagerPre},
    },
    wildcard::Wildcard,
};

/// A pack, loaded for a language whose packages it knows: it is given texts, and reaches nothing
/// else.
pub struct Pack {
    /// The language.
    pub language: Arc<Language>,
    engine: Engine,
    packager: PackagerPre<Wasi>,
    /// The same, when it reads alias files too.
    aliaser: Option<AliaserPre<Wasi>>,
}

/// What a pack runs with: a system that has nothing but its own memory.
struct Wasi {
    context: WasiCtx,
    table: ResourceTable,
}

impl WasiView for Wasi {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.context, table: &mut self.table }
    }
}

impl Pack {
    /// The one that is `wasm`, for `language`.
    ///
    /// # Errors
    ///
    /// When it is none, or was built for another version of the contract, or reads alias files as
    /// another contract says.
    pub fn load(engine: &Engine, wasm: &[u8], language: Arc<Language>) -> Result<Self> {
        let component =
            wasm::runtime::compile_component(engine, wasm).map_err(|error| told(&error));
        let component = component.context("is not a pack")?;
        versioned(engine, &component)?;
        let link = || -> wasmtime::Result<_> {
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            let module = linker.instantiate_pre(&component)?;
            Ok((PackagerPre::new(module.clone())?, module))
        };
        let (packager, module) = link().map_err(|error| told(&error)).context("is not a pack")?;
        let aliaser = aliaser(engine, module)?;
        Ok(Self { language, engine: engine.clone(), packager, aliaser })
    }

    /// What its manifests are called, when it has them.
    pub(crate) fn manifest_name(&self) -> Option<Wildcard> {
        self.packaging()?.manifest.as_deref().map(Wildcard::from)
    }

    /// What its files are called that only say what a workspace is, when it has them.
    pub(crate) fn workspace_name(&self) -> Option<Wildcard> {
        self.packaging()?.workspace.as_deref().map(Wildcard::from)
    }

    /// The kinds of its alias files, in order: each the names of which one stands for the next.
    pub(crate) fn alias_kinds(&self) -> &[Vec<String>] {
        self.packaging().map_or(&[], |packaging| &packaging.aliases)
    }

    fn packaging(&self) -> Option<&Packaging> {
        self.language.definition.package.as_ref()
    }

    /// What the manifest that is `text` says, with the texts of those it inherits from `above`,
    /// the nearest first.
    pub(crate) fn manifest(&self, text: &str, above: &[String]) -> Result<Manifest> {
        let said = self.call(|module, store| module.call_manifest(store, text, above))?;
        said.map_err(|error| anyhow!(error))
    }

    /// What the workspace file that is `text` says.
    pub(crate) fn workspace(&self, text: &str) -> Result<contract::manifests::Workspace> {
        let said = self.call(|module, store| module.call_workspace(store, text))?;
        said.map_err(|error| anyhow!(error))
    }

    /// Whether a package of `version`, if it says one, is one that `requirement` takes.
    pub(crate) fn fits(&self, version: Option<&str>, requirement: &str) -> Result<Fit> {
        self.call(|module, store| module.call_fits(store, version, requirement))
    }

    /// What the alias file called `name`, that is `text`, says: nothing, when this one does not
    /// read such files.
    pub(crate) fn alias_file(&self, name: &str, text: &str) -> Result<Settings> {
        let Some(aliaser) = &self.aliaser else { return Ok(nothing()) };
        let mut store = self.store();
        let module = aliaser.instantiate(&mut store);
        let said =
            module.and_then(|module: Aliaser| module.call_alias_file(&mut store, name, text));
        let said = said.map_err(|error| told(&error))?;
        said.map_err(|error| anyhow!(error))
    }

    fn store(&self) -> Store<Wasi> {
        let context = WasiCtxBuilder::new().build();
        Store::new(&self.engine, Wasi { context, table: ResourceTable::new() })
    }

    fn call<T>(
        &self,
        ask: impl Fn(&Packager, &mut Store<Wasi>) -> wasmtime::Result<T>,
    ) -> Result<T> {
        let mut store = self.store();
        let module = self.packager.instantiate(&mut store);
        module.and_then(|module| ask(&module, &mut store)).map_err(|error| told(&error))
    }
}

/// Refuses `component` when it was built for another version of the contract, which each name it
/// imports of the contract says.
///
/// # Errors
///
/// When one of them names another version, or none.
fn versioned(engine: &Engine, component: &Component) -> Result<()> {
    let component = component.component_type();
    let names = component.imports(engine).map(|(name, _)| name);
    let interfaces = names.filter_map(|name| name.strip_prefix(contract::PACKAGE));
    let mut versions = interfaces.map(|one| one.rsplit_once('@').map(|(_, version)| version));
    let this = versions.all(|version| version == Some(contract::VERSION));
    ensure!(this, "was built for another version of the contract");
    Ok(())
}

/// What reads the alias files of `module`: none when it exports only what a packager does.
///
/// # Errors
///
/// When it exports more, and that is not the aliaser: it was built for another contract.
fn aliaser(engine: &Engine, module: InstancePre<Wasi>) -> Result<Option<AliaserPre<Wasi>>> {
    let component = module.component().component_type();
    if component.exports(engine).all(|(name, _)| PACKAGER.contains(&name)) {
        return Ok(None);
    }
    let aliaser = AliaserPre::new(module).map_err(|error| told(&error));
    aliaser.map(Some).context("was built for another contract")
}

/// `error` of the runtime as one message, with what it was in: a person reads all of it.
fn told(error: &wasmtime::Error) -> anyhow::Error {
    anyhow!("{error:#}")
}

/// What an alias file says that says nothing.
const fn nothing() -> Settings {
    let coverage = contract::aliases::Coverage { files: None, include: None, exclude: None };
    Settings { extends: Vec::new(), references: Vec::new(), base: None, aliases: None, coverage }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use wasmtime::{
        Engine,
        component::{Component, Linker},
    };
    use wasmtime_wasi::p2::add_to_linker_sync;
    use wit_component::{ComponentEncoder, IndexType, StringEncoding};
    use wit_parser::{ManglingAndAbi, Resolve};

    use super::{aliaser, versioned};

    /// The contract, as packs are built from it.
    const CONTRACT: &str = include_str!("../../../package.wit");

    /// A module that does nothing, built for `world` of `contract`.
    fn module(contract: &str, world: &str) -> Result<(Engine, Component)> {
        let mut resolve = Resolve::default();
        let package = resolve.push_str("package.wit", contract)?;
        let world = resolve.select_world(&[package], Some(world))?;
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
        let engine = Engine::default();
        let component = Component::new(&engine, wasm)?;
        Ok((engine, component))
    }

    /// Whether a module built for `world` of `contract` reads alias files, as a pack.
    fn reads_alias_files(contract: &str, world: &str) -> Result<bool> {
        let (engine, component) = module(contract, world)?;
        let mut linker = Linker::new(&engine);
        add_to_linker_sync(&mut linker)?;
        let module = linker.instantiate_pre(&component)?;
        Ok(aliaser(&engine, module)?.is_some())
    }

    #[test]
    fn a_pack_built_for_this_version_is_taken() -> Result<()> {
        let (engine, component) = module(CONTRACT, "pack")?;
        versioned(&engine, &component)
    }

    #[test]
    fn a_pack_built_for_another_version_is_refused_as_such() {
        // Packs built before a manifest's record was `manifest`: they called it `package`.
        let (this, rest) = CONTRACT.split_once('\n').unwrap();
        let before = "package opentyped:packages@0.3.0;";
        assert_ne!(this, before);
        let (engine, component) = module(&format!("{before}\n{rest}"), "pack").unwrap();
        let error = format!("{:#}", versioned(&engine, &component).unwrap_err());
        assert!(error.contains("was built for another version of the contract"), "{error}");
    }

    #[test]
    fn a_packager_reads_no_alias_files() {
        assert!(!reads_alias_files(CONTRACT, "packager").unwrap());
    }

    #[test]
    fn a_pack_reads_alias_files() {
        assert!(reads_alias_files(CONTRACT, "pack").unwrap());
    }

    #[test]
    fn a_pack_built_for_another_contract_is_refused() {
        // Before alias files were one word, a pack answered them as `mapping`.
        let old = CONTRACT.replace("export alias-file:", "export mapping:");
        let changed = CONTRACT.replace("-> result<settings, string>", "-> result<string, string>");
        for contract in [old, changed] {
            let error = reads_alias_files(&contract, "pack").unwrap_err();
            assert!(format!("{error:#}").contains("was built for another contract"), "{error:#}");
        }
    }
}
