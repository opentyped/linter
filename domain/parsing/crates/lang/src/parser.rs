//! What parses files, one at a time.

use anyhow::{Context as _, Result};
use tree_sitter::{WasmStore, wasmtime::Engine};

use crate::{Language, Unit, reading};

/// Reads code, one file at a time, with grammars that are WASM. It is kept, for a grammar takes
/// longer to load into it than most files to read.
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
    /// When the language does not match the file, parsing was given up, or the language
    /// definition captures arguments before the name they belong to.
    pub fn read(&mut self, language: &Language, name: &str, text: &str) -> Result<Unit> {
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let dialect = language.dialect(extension).context("it is in another language")?;
        self.0.set_language(&dialect.grammar)?;
        let tree = self.0.parse(text, None).context("parsing was given up")?;
        reading::read(&language.definition, dialect, &tree, text, stem)
    }
}
