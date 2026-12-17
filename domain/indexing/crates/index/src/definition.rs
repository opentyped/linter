use anyhow::Result;
use serde::Deserialize;

/// A model's file, as written in `models/`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    /// What it is called.
    pub(crate) name: String,
    /// The vectors of its pieces.
    pub(crate) weights: Part,
    /// How a text is taken apart.
    pub(crate) words: Part,
    /// How the two are used.
    pub(crate) config: Part,
}

/// One of its files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    /// Where it is.
    pub(crate) url: String,
    /// What it is, in hex.
    pub(crate) sha256: String,
}

/// The one that is used where nobody names another.
const OWN: &str = include_str!("../../../models/potion.toml");

impl Definition {
    /// The one that is used where nobody names another.
    ///
    /// # Errors
    ///
    /// Never, when this was built as it was tested.
    pub(crate) fn own() -> Result<Self> {
        Self::parse(OWN)
    }

    /// Reads a model's file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub(crate) fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }
}
