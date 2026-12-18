use anyhow::{Context as _, Result};
use serde::Deserialize;
use source::{Address, Cache};

/// One of a model's files, to be downloaded: where it is fetched from, and what it must be.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Download {
    /// Where it is.
    url: String,
    /// Its SHA-256, in hex.
    sha256: String,
}

impl Download {
    /// Whether it is in `cache`: then nothing is fetched to read it.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        self.sha256.parse().is_ok_and(|sha256| cache.has(sha256))
    }

    /// Its bytes, from `cache`, fetched where it is not there yet.
    ///
    /// # Errors
    ///
    /// When it cannot be fetched, or is another.
    pub(crate) fn fetch(&self, cache: &Cache) -> Result<Vec<u8>> {
        let sha256 = self.sha256.parse().with_context(|| format!("of {}", self.url))?;
        self.url.parse::<Address>()?.load(sha256, cache)
    }
}
