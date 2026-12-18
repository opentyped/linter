//! The languages code is read in.

mod builtins;

use std::sync::Arc;

use anyhow::{Context as _, Result, ensure};
use lang::{Definition, Language, Packaging};
use packaging::Pack;
use wasmtime::Engine;

pub use self::builtins::Builtins;
use crate::{Location, Pin, Root, Store};

/// The languages a codebase is read in, and what knows their packages.
#[derive(Clone)]
pub struct Languages {
    /// Each of them.
    pub all: Vec<Arc<Language>>,
    pub(crate) packs: Vec<Arc<Pack>>,
    /// The runtime they were loaded in, which reads with them.
    pub(crate) runtime: Engine,
}

impl Languages {
    /// Those of `definitions`, each with where its file is, loaded in `runtime`: what they name is
    /// had from under `root`, or from `store`.
    ///
    /// # Errors
    ///
    /// When one is there twice, or something of it does not load.
    pub fn load(
        definitions: Vec<(Location, Definition)>,
        root: &Root,
        store: &Store,
        runtime: &Engine,
    ) -> Result<Self> {
        let mut languages = Self { all: Vec::new(), packs: Vec::new(), runtime: runtime.clone() };
        for (location, definition) in definitions {
            let name = &definition.name;
            let twice = languages.all.iter().any(|known| known.definition.name == *name);
            ensure!(!twice, "`{name}` is there twice: {location} is another file of it");
            languages.add(definition, &location, root, store)?;
        }
        Ok(languages)
    }

    /// Has the language of `definition`, whose file is at `location`, be one of them: the modules
    /// it names beside it are had from under `root`, or from `store`.
    fn add(
        &mut self,
        definition: Definition,
        location: &Location,
        root: &Root,
        store: &Store,
    ) -> Result<()> {
        let load = |module: &str, sha256: Option<&str>| {
            let sha256 = sha256.map(str::parse).transpose()?;
            let pin = Pin::new(location.beside(module), sha256);
            pin.with_context(|| format!("{location} gives no sha256 of {module}"))?
                .load(root, store)
        };
        let language =
            Language::new(&self.runtime, definition, |module, sha| load(module, Some(sha)))?;
        if let Some(Packaging { module, sha256, .. }) = language.definition.package.as_ref() {
            let pack =
                Pack::load(&self.runtime, &load(module, sha256.as_deref())?, Arc::clone(&language));
            self.packs.push(Arc::new(pack.with_context(|| module.clone())?));
        }
        self.all.push(language);
        Ok(())
    }
}
