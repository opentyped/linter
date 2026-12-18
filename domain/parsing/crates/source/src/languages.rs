use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow, ensure};
use include_dir::{Dir, File, include_dir};
use lang::{Definition, Language, Packaging};
use packaging::Pack;
use wasmtime::{Cache, CacheConfig, Config, Engine};

use crate::{Location, Pin, Root, Sha256, Store};

/// An engine for modules, which keeps what it compiled in wasmtime's own cache.
///
/// # Errors
///
/// When there is no place for that cache.
pub fn engine() -> Result<Engine> {
    let engine = || {
        let mut config = Config::new();
        config.cache(Some(Cache::new(CacheConfig::new())?));
        Engine::new(&config)
    };
    engine().map_err(|error| anyhow!("starting wasmtime: {error:#}"))
}

/// Those a program knows by itself, and where each was: what it names may be beside it.
static KNOWN: Dir = include_dir!("$LANGUAGES");

/// The languages a codebase is read in, and what knows their packages.
#[derive(Clone)]
pub struct Languages {
    /// Each of them.
    pub all: Vec<Arc<Language>>,
    pub(crate) packs: Vec<Arc<Pack>>,
    pub(crate) engine: Engine,
}

impl Languages {
    /// What says which languages this program knows by itself: another when one of them changes.
    #[must_use]
    pub fn mark() -> String {
        Sha256::of(&KNOWN.files().flat_map(File::contents).copied().collect::<Vec<u8>>())
            .to_string()
    }

    /// Those this program knows by itself that some of `files` are written in: what they name is
    /// had from under `root`, or from `store`.
    ///
    /// # Errors
    ///
    /// When something of one does not load.
    pub fn known(files: &[String], root: &Root, store: &Store) -> Result<Self> {
        let mut definitions = Vec::new();
        for file in KNOWN.files() {
            let name = file.path().display();
            let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
            let definition = text.parse::<Definition>().with_context(|| name.to_string())?;
            if files.iter().any(|path| definition.reads(path)) {
                let location = Location::from(format!("{}/{name}", env!("LANGUAGES")).as_str());
                definitions.push((location, definition));
            }
        }
        Self::load(definitions, root, store)
    }

    /// Those of `definitions`, each with where its file is: what it names is had from under `root`,
    /// or from `store`.
    ///
    /// # Errors
    ///
    /// When one is there twice, or something of it does not load.
    pub fn load(
        definitions: Vec<(Location, Definition)>,
        root: &Root,
        store: &Store,
    ) -> Result<Self> {
        let mut languages = Self { all: Vec::new(), packs: Vec::new(), engine: engine()? };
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
            Language::new(&self.engine, definition, |module, sha| load(module, Some(sha)))?;
        if let Some(Packaging { module, sha256, .. }) = language.definition.package.as_ref() {
            let pack =
                Pack::load(&self.engine, &load(module, sha256.as_deref())?, Arc::clone(&language));
            self.packs.push(Arc::new(pack.with_context(|| module.clone())?));
        }
        self.all.push(language);
        Ok(())
    }
}
