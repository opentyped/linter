use anyhow::{Context as _, Result};
use tree_sitter::{WasmStore, wasmtime::Engine};

use crate::{Extract, Language};

/// Reads code, one file at a time, with grammars that are WASM.
pub struct Parser(tree_sitter::Parser);

impl Parser {
    /// One whose grammars run in `engine`, the one their languages were loaded with.
    ///
    /// # Errors
    ///
    /// When nothing can run in there.
    pub fn new(engine: &Engine) -> Result<Self> {
        let mut parser = tree_sitter::Parser::new();
        parser.set_wasm_store(WasmStore::new(engine)?)?;
        Ok(Self(parser))
    }

    /// What `text` says, of a file called `name`, in `language`.
    ///
    /// # Errors
    ///
    /// When that is not the language of such a file.
    pub fn read(&mut self, language: &Language, name: &str, text: &str) -> Result<Extract> {
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let dialect = language.dialect(extension).context("it is in another language")?;
        self.0.set_language(&dialect.grammar)?;
        let tree = self.0.parse(text, None).context("parsing was given up")?;
        Ok(Extract::read((language, dialect), &tree, text, stem))
    }
}
