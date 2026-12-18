//! The module that knows one package manager's files.

mod contract;

use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow};
use lang::{Language, Packaging};
use wasmtime::{
    Engine, Store,
    component::{Component, Linker, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView, p2::add_to_linker_sync};

use crate::{answer::Answer, pattern::Pattern};
use contract::{
    Packager, PackagerPre,
    aliaser::{
        Aliaser, AliaserPre,
        opentyped::packages::aliases::{Coverage, Settings},
    },
    opentyped::packages::manifests::{Fit, Package, Workspace},
};

pub(crate) use contract::{aliaser::opentyped::packages::aliases, opentyped::packages::manifests};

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
    /// When it is none.
    pub fn load(engine: &Engine, wasm: &[u8], language: Arc<Language>) -> Result<Self> {
        let load = || -> wasmtime::Result<_> {
            let component = Component::new(engine, wasm)?;
            let mut linker = Linker::new(engine);
            add_to_linker_sync(&mut linker)?;
            let module = linker.instantiate_pre(&component)?;
            Ok((PackagerPre::new(module.clone())?, AliaserPre::new(module).ok()))
        };
        let (packager, aliaser) =
            load().map_err(|error| anyhow!("{error:#}")).context("is not a pack")?;
        Ok(Self { language, engine: engine.clone(), packager, aliaser })
    }

    /// What its manifests are called, when it has them.
    pub(crate) fn manifest_name(&self) -> Option<Pattern> {
        self.packaging()?.manifest.as_deref().map(Pattern::from)
    }

    /// What its files are called that only say what a workspace is, when it has them.
    pub(crate) fn workspace_name(&self) -> Option<Pattern> {
        self.packaging()?.workspace.as_deref().map(Pattern::from)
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
    pub(crate) fn manifest(&self, text: &str, above: &[String]) -> Result<Package> {
        let said = self.call(|module, store| module.call_manifest(store, text, above))?;
        said.map_err(|error| anyhow!(error))
    }

    /// What the workspace file that is `text` says.
    pub(crate) fn workspace(&self, text: &str) -> Result<Workspace> {
        let said = self.call(|module, store| module.call_workspace(store, text))?;
        said.map_err(|error| anyhow!(error))
    }

    /// Whether a package of `version`, if it says one, is one that `requirement` takes.
    pub(crate) fn fits(&self, version: Option<&str>, requirement: &str) -> Result<Answer> {
        let fit = self.call(|module, store| module.call_fits(store, version, requirement))?;
        Ok(match fit {
            Fit::Yes => Answer::Yes,
            Fit::No => Answer::No,
            Fit::Unknown => Answer::Unknown,
        })
    }

    /// What the alias file called `name`, that is `text`, says: nothing, when this one does not
    /// read such files.
    pub(crate) fn alias_file(&self, name: &str, text: &str) -> Result<Settings> {
        let Some(aliaser) = &self.aliaser else { return Ok(nothing()) };
        let mut store = self.store();
        let module = aliaser.instantiate(&mut store);
        let said =
            module.and_then(|module: Aliaser| module.call_alias_file(&mut store, name, text));
        let said = said.map_err(|error| anyhow!("{error:#}"))?;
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
        module.and_then(|module| ask(&module, &mut store)).map_err(|error| anyhow!("{error:#}"))
    }
}

/// What an alias file says that says nothing.
const fn nothing() -> Settings {
    let coverage = Coverage { files: None, include: None, exclude: None };
    Settings { extends: Vec::new(), references: Vec::new(), base: None, aliases: None, coverage }
}
