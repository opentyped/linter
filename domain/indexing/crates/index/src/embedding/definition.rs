use anyhow::Result;
use serde::Deserialize;
use source::Cache;

use super::Download;

/// What a model is, as its file in `models/` says: its name, and the three files it is read from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    /// What it is called.
    pub(crate) name: String,
    /// The vectors of its pieces.
    pub(crate) weights: Download,
    /// How a text is cut into pieces: its tokenizer.
    pub(crate) tokenizer: Download,
    /// How the two are used.
    pub(crate) config: Download,
}

/// The one that is used: no other is offered.
const OWN: &str = include_str!("../../../../models/potion.toml");

impl Definition {
    /// The one that is used: no other is offered.
    ///
    /// # Errors
    ///
    /// Never, when this was built as it was tested.
    pub(crate) fn own() -> Result<Self> {
        Ok(toml::from_str(OWN)?)
    }

    /// Whether all its files are in `cache`: then it can be read without fetching anything.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        [&self.weights, &self.tokenizer, &self.config]
            .iter()
            .all(|download| download.is_kept(cache))
    }
}
