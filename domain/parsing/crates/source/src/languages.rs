use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow, ensure};
use include_dir::{Dir, File, include_dir};
use lang::{Definition, Language, Packaging};
use manifest::Ecosystem;
use manifest::Packager;
use wasmtime::{Cache, CacheConfig, Config, Engine};

use crate::{Modules, digest};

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
    pub(crate) ecosystems: Vec<Ecosystem>,
    pub(crate) engine: Engine,
}

impl Languages {
    /// What says which languages this program knows by itself: another when one of them changes.
    #[must_use]
    pub fn mark() -> String {
        digest(&KNOWN.files().flat_map(File::contents).copied().collect::<Vec<u8>>())
    }

    /// Those this program knows by itself that some of `files` are written in.
    ///
    /// # Errors
    ///
    /// When something of one does not load.
    pub fn known(modules: &Modules, files: &[String]) -> Result<Self> {
        let mut definitions = Vec::new();
        for file in KNOWN.files() {
            let name = file.path().display();
            let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
            let definition = Definition::parse(text).with_context(|| name.to_string())?;
            if files.iter().any(|path| definition.reads(path)) {
                definitions.push((format!("{}/{name}", env!("LANGUAGES")), definition));
            }
        }
        Self::load(modules, definitions)
    }

    /// Those of `definitions`, each with where its file is: what it names is had from `modules`.
    ///
    /// # Errors
    ///
    /// When one is there twice, or something of it does not load.
    pub fn load(modules: &Modules, definitions: Vec<(String, Definition)>) -> Result<Self> {
        let engine = engine()?;
        let (mut all, mut ecosystems) = (Vec::<Arc<Language>>::new(), Vec::new());
        for (path, definition) in definitions {
            let name = &definition.name;
            let twice = all.iter().any(|known| known.name() == name);
            ensure!(!twice, "`{name}` is there twice: {path} is another file of it");
            let grammar = |module: &str, sha: &str| modules.beside(&path, module, Some(sha));
            let language = Language::new(&engine, definition, grammar)?;
            if let Some(Packaging { module, sha256, .. }) = language.definition.package.as_ref() {
                let wasm = modules.beside(&path, module, sha256.as_deref())?;
                let packager = Packager::load(&engine, &wasm).with_context(|| module.clone())?;
                let language = Arc::clone(&language);
                ecosystems.push(Ecosystem { language, packager: Arc::new(packager) });
            }
            all.push(language);
        }
        Ok(Self { all, ecosystems, engine })
    }
}
