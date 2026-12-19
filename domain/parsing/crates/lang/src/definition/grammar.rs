//! One grammar of a language.

use hash::Sha256;
use serde::Deserialize;

use super::digest;

/// What some files of a language are read with.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Grammar {
    /// The URL of its WASM module, or its path from the language's file.
    pub(crate) module: String,
    /// What that is: who takes the language takes the grammar it was written for.
    #[serde(deserialize_with = "digest::written")]
    pub(crate) sha256: Sha256,
    /// What the files end in, without the dot; nothing when they are known by name.
    #[serde(default)]
    pub(crate) extensions: Vec<String>,
    /// What its syntax means, beside what the language's query says.
    #[serde(default)]
    pub(crate) query: String,
}

impl Grammar {
    /// Whether it reads files that end in `extension`.
    pub(crate) fn reads(&self, extension: &str) -> bool {
        self.extensions.iter().any(|known| known == extension)
    }
}
