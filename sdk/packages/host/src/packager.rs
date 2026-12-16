use anyhow::{Context as _, Result, anyhow};
use wasmtime::{
    Engine, Store,
    component::{Component, Linker, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView, p2::add_to_linker_sync};

use crate::bindings::{
    self, PackagerPre,
    aliaser::{Aliaser, AliaserPre, opentyped::packages::aliases::Aliasing},
    opentyped::packages::manifests::{Manifest, Workspace},
};

/// A packager, loaded.
pub struct Packager {
    engine: Engine,
    module: PackagerPre<Nothing>,
    /// The same, when it knows of aliases too.
    aliaser: Option<AliaserPre<Nothing>>,
}

/// What it may reach: nothing but its own memory.
struct Nothing {
    wasi: WasiCtx,
    table: ResourceTable,
}

impl WasiView for Nothing {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}

impl Packager {
    /// The one that is `wasm`.
    ///
    /// # Errors
    ///
    /// When it is none.
    pub fn load(engine: &Engine, wasm: &[u8]) -> Result<Self> {
        let load = || -> wasmtime::Result<_> {
            let component = Component::new(engine, wasm)?;
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            let module = linker.instantiate_pre(&component)?;
            Ok((PackagerPre::new(module.clone())?, AliaserPre::new(module).ok()))
        };
        let (module, aliaser) =
            load().map_err(|error| anyhow!("{error:#}")).context("is not a packager")?;
        Ok(Self { engine: engine.clone(), module, aliaser })
    }

    /// What the manifest that is `text`, and inherits from those `above`, says.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn read(&self, text: &str, above: &[String]) -> Result<Manifest> {
        let said = self.call(|module, store| module.call_describe(store, text, above))?;
        said.map_err(|error| anyhow!(error))
    }

    /// What the file that is `text`, and only says what a workspace is, says.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn gather(&self, text: &str) -> Result<Workspace> {
        let said = self.call(|module, store| module.call_gather(store, text))?;
        said.map_err(|error| anyhow!(error))
    }

    /// Whether a package of `version` is what `needed` asks for, when that is known.
    ///
    /// # Errors
    ///
    /// When it breaks.
    pub fn fits(&self, version: Option<&str>, needed: &str) -> Result<Option<bool>> {
        self.call(|module, store| module.call_fits(store, version, needed))
    }

    /// What the file called `name`, that is `text`, calls others; nothing when this one does not
    /// know of such files.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn aliases(&self, name: &str, text: &str) -> Result<Option<Aliasing>> {
        let Some(aliaser) = &self.aliaser else { return Ok(None) };
        let mut store = self.store();
        let module = aliaser.instantiate(&mut store);
        let said = module.and_then(|module: Aliaser| module.call_aliases(&mut store, name, text));
        let said = said.map_err(|error| anyhow!("{error:#}"))?;
        said.map(Some).map_err(|error| anyhow!(error))
    }

    fn store(&self) -> Store<Nothing> {
        let wasi = WasiCtxBuilder::new().build();
        Store::new(&self.engine, Nothing { wasi, table: ResourceTable::new() })
    }

    fn call<T>(
        &self,
        ask: impl Fn(&bindings::Packager, &mut Store<Nothing>) -> wasmtime::Result<T>,
    ) -> Result<T> {
        let mut store = self.store();
        let module = self.module.instantiate(&mut store);
        module.and_then(|module| ask(&module, &mut store)).map_err(|error| anyhow!("{error:#}"))
    }
}
