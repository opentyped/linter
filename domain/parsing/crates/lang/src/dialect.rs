//! One grammar of a language, loaded, with the language's query compiled for it.

use anyhow::{Context as _, Result, bail};
use strum::VariantArray as _;
use tree_sitter::{
    Query, WasmStore,
    wasmtime::{Engine, Module},
};

use crate::{
    Definition,
    definition::{Capture, Grammar},
    unit::{declaration::Kind, piece::Shape},
};

/// A grammar, loaded, with its query: `.tsx` is a dialect of the language of `.ts`.
#[derive(Debug)]
pub(crate) struct Dialect {
    /// The grammar, loaded.
    pub(crate) grammar: tree_sitter::Language,
    /// The language's query and the grammar's own after it, compiled for the grammar.
    pub(crate) query: Query,
    /// What each capture of the query says, by its index.
    pub(crate) captures: Vec<Capture>,
}

impl Dialect {
    /// `grammar` of `definition`, its module the bytes `wasm`, run in `engine`.
    ///
    /// # Errors
    ///
    /// When it is no grammar, or the query does not fit it.
    pub(crate) fn load(
        engine: &Engine,
        definition: &Definition,
        grammar: &Grammar,
        wasm: &[u8],
    ) -> Result<Self> {
        let name = grammar_name(engine, wasm).context("is not a grammar")?;
        let loaded = WasmStore::new(engine)?.load_language(&name, wasm)?;
        let query = Query::new(&loaded, &format!("{}{}", definition.query.text, grammar.query))?;
        let captures = query.capture_names().iter().map(|word| word.parse());
        let captures = captures.collect::<Result<Vec<Capture>>>()?;
        Ok(Self { grammar: loaded, query, captures })
    }

    /// Whether its captures have every kind and shape but those `definition` lacks: what makes a
    /// rule work the same in every language.
    ///
    /// # Errors
    ///
    /// When it does not.
    pub(crate) fn covers(&self, definition: &Definition) -> Result<()> {
        let kinds = Kind::VARIANTS.iter().filter(|kind| **kind != Kind::File);
        let kinds = kinds.map(|kind| (<&str>::from(kind), Capture::Kind(*kind)));
        let shapes =
            Shape::VARIANTS.iter().map(|shape| (<&str>::from(shape), Capture::Shape(*shape)));
        for (word, capture) in kinds.chain(shapes) {
            match (self.captures.contains(&capture), definition.lacks(word)) {
                (false, false) => bail!("nothing captures `@{word}`, and it is not in `without`"),
                (true, true) => bail!("`{word}` is in `without`, and captured"),
                _ => {}
            }
        }
        let odd = definition.query.without.iter();
        let mut odd =
            odd.filter(|word| word.parse::<Kind>().is_err() && word.parse::<Shape>().is_err());
        odd.next()
            .map_or(Ok(()), |word| bail!("`without` names `{word}`, which is no kind or shape"))
    }
}

/// The grammar's own name: its module exports the function `tree_sitter_<name>`, beside
/// those of its scanner, `tree_sitter_<name>_external_scanner_…`.
fn grammar_name(engine: &Engine, wasm: &[u8]) -> Option<String> {
    let binary = wat::parse_bytes(wasm).ok()?;
    let module = Module::from_binary(engine, &binary).ok()?;
    let mut names = module.exports().filter_map(|export| {
        let name = export.name().strip_prefix("tree_sitter_")?;
        let plain = export.ty().func().is_some_and(|of| of.params().len() == 0);
        (plain && !name.contains("_external_scanner_")).then(|| name.to_owned())
    });
    names.next()
}

#[cfg(test)]
mod tests {
    use super::{Engine, grammar_name};

    #[test]
    fn grammar_export_in_text_module() {
        let text = br#"(module (func (export "tree_sitter_sample")))"#;
        assert_eq!(grammar_name(&Engine::default(), text).as_deref(), Some("sample"));
    }
}
