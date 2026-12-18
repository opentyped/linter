//! One grammar of a language.

use serde::Deserialize;

/// What some files of a language are read with.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grammar {
    /// The URL of its WASM module, or its path from the language's file.
    pub module: String,
    /// What that is, in hex: who takes the language takes the grammar it was written for.
    pub sha256: String,
    /// What the files end in, without the dot; nothing when they are known by name.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// What its syntax means, beside what the language's query says.
    #[serde(default)]
    pub query: String,
}

impl Grammar {
    /// Whether it reads files that end in `extension`.
    #[must_use]
    pub fn reads(&self, extension: &str) -> bool {
        self.extensions.iter().any(|known| known == extension)
    }
}
