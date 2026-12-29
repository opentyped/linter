//! The model that finds code by what a text means: what it is (`Definition`), its files (`Download`), and the model
//! read from them (`Model`).

mod definition;
mod download;
mod model;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use ::download::Cache;
use anyhow::Result;
use definition::Definition;
use download::Download;
use model::Model;
use store::Encoder;

/// Keep one locally installed encoder loaded between queries.
#[derive(Default)]
pub struct Embeddings {
    loaded: Mutex<Option<(PathBuf, Arc<Model>)>>,
}

impl Embeddings {
    /// Start without a loaded model.
    #[must_use]
    pub const fn new() -> Self {
        Self { loaded: Mutex::new(None) }
    }

    /// Search guidance using the prose model or an existing code-only installation.
    /// No files are downloaded. Without a local model, callers use text search.
    ///
    /// # Errors
    /// When the cached model cannot be read or decoded.
    pub fn cached(&self, cache: &Cache) -> Result<Option<Arc<dyn Encoder + Send + Sync>>> {
        let prose = Definition::prose()?;
        let installed = if prose.is_kept(cache) {
            Some(prose)
        } else {
            Self::available(cache)?.then(Definition::potion).transpose()?
        };
        let Some(model) = self.load(cache, installed)? else { return Ok(None) };
        Ok(Some(model))
    }

    pub(crate) fn fetch(cache: &Cache) -> Result<Self> {
        let model = Model::fetch(&Definition::potion()?, cache)?;
        Definition::prose()?.install(cache)?;
        Ok(Self { loaded: Mutex::new(Some((cache.directory().to_owned(), Arc::new(model)))) })
    }

    pub(crate) fn available(cache: &Cache) -> Result<bool> {
        Ok(Definition::potion()?.is_kept(cache))
    }

    /// Use the same availability decision for the index fingerprint and its vectors.
    pub(crate) fn model(&self, cache: &Cache, available: bool) -> Result<Option<Arc<Model>>> {
        self.load(cache, available.then(Definition::potion).transpose()?)
    }

    fn load(&self, cache: &Cache, installed: Option<Definition>) -> Result<Option<Arc<Model>>> {
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(definition) = installed else {
            *loaded = None;
            return Ok(None);
        };
        if let Some((path, model)) = &*loaded
            && path == cache.directory()
            && model.name() == definition.name
        {
            return Ok(Some(Arc::clone(model)));
        }
        let model = Arc::new(Model::cached(&definition, cache)?);
        *loaded = Some((cache.directory().to_owned(), Arc::clone(&model)));
        drop(loaded);
        Ok(Some(model))
    }
}
