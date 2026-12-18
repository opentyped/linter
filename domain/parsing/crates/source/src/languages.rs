//! The languages code is read in.

mod builtins;

use std::{slice, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use lang::{Definition, Language, definition::Packaging};
use packaging::Pack;

pub use self::builtins::Builtins;
use crate::{
    Cache, Root,
    wasm::{Location, Pin, runtime::Engine},
};

/// The languages code is read in, in their order, and what reads their packages.
#[derive(Clone)]
pub struct Languages {
    /// Each of them.
    all: Vec<Arc<Language>>,
    /// What reads the manifests of those that have packages.
    pub(crate) packs: Vec<Arc<Pack>>,
    /// The runtime they were loaded in, which reads with them.
    pub(crate) runtime: Engine,
}

impl Languages {
    /// Those of `definitions`, each with where its file is, loaded in `runtime`: what they name is
    /// had from under `root`, or from `cache`.
    ///
    /// # Errors
    ///
    /// When one is there twice, or something of it does not load.
    pub fn load(
        definitions: Vec<(Location, Definition)>,
        root: &Root,
        cache: &Cache,
        runtime: &Engine,
    ) -> Result<Self> {
        let mut languages = Self { all: Vec::new(), packs: Vec::new(), runtime: runtime.clone() };
        for (location, definition) in definitions {
            let name = &definition.name;
            let twice = languages.all.iter().any(|known| known.definition.name == *name);
            ensure!(!twice, "`{name}` is there twice: {location} is another file of it");
            languages.add(definition, &location, root, cache)?;
        }
        Ok(languages)
    }

    /// Has the language of `definition`, whose file is at `location`, be one of them: the modules
    /// it names beside it are had from under `root`, or from `cache`.
    fn add(
        &mut self,
        definition: Definition,
        location: &Location,
        root: &Root,
        cache: &Cache,
    ) -> Result<()> {
        let load = |module: &str, sha256: Option<&str>| {
            let sha256 = sha256.map(str::parse).transpose()?;
            let pin = Pin::new(location.beside(module), sha256);
            pin.with_context(|| format!("{location} gives no sha256 of {module}"))?
                .load(root, cache)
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

    /// Each of them, in their order.
    pub fn iter(&self) -> slice::Iter<'_, Arc<Language>> {
        self.all.iter()
    }

    /// The one that reads the file at `path`: the first that does.
    #[must_use]
    pub fn reading(&self, path: &str) -> Option<&Arc<Language>> {
        self.all.iter().find(|language| language.definition.reads(path))
    }
}

/// Each of them, in their order.
impl<'a> IntoIterator for &'a Languages {
    type Item = &'a Arc<Language>;
    type IntoIter = slice::Iter<'a, Arc<Language>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
