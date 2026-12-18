//! A language: a definition with its grammars loaded, ready to read files with.

mod capture;
mod dialect;

use std::sync::Arc;

use anyhow::{Context as _, Result};
use tree_sitter::wasmtime::Engine;

pub(crate) use self::{capture::Capture, dialect::Dialect};
use crate::{Definition, definition::Grammar};

/// A language ready to read files with.
#[derive(Debug)]
pub struct Language {
    /// What its file says.
    pub definition: Definition,
    /// Its grammars, loaded, in the order the definition has them.
    dialects: Vec<Dialect>,
}

impl Language {
    /// The language of `definition`, the module of each of its grammars read by `load`.
    ///
    /// # Errors
    ///
    /// When a grammar does not load, or the query does not fit it, or does not say all the
    /// language has.
    pub fn new(
        engine: &Engine,
        definition: Definition,
        load: impl Fn(&str, &str) -> Result<Vec<u8>>,
    ) -> Result<Arc<Self>> {
        let dialect = |grammar: &Grammar| {
            let wasm = load(&grammar.module, &grammar.sha256)?;
            let dialect = Dialect::load(engine, &definition, grammar, &wasm).and_then(|dialect| {
                dialect.covers(&definition)?;
                Ok(dialect)
            });
            dialect.with_context(|| format!("{}: {}", definition.name, grammar.module))
        };
        let dialects = definition.grammars.iter().map(dialect).collect::<Result<_>>()?;
        Ok(Arc::new(Self { definition, dialects }))
    }

    /// What files ending in `extension` are read with, when they are its.
    pub(crate) fn dialect(&self, extension: &str) -> Option<&Dialect> {
        let mut loaded = self.definition.grammars.iter().zip(&self.dialects);
        loaded.find(|(grammar, _)| grammar.reads(extension)).map(|(_, dialect)| dialect)
    }
}
