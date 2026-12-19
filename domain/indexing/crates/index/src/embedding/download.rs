use anyhow::{Context as _, Result};
use download::{Address, Cache};
use hash::Sha256;

/// One of a model's files, to be downloaded: where it is fetched from, and what it must be.
#[derive(Debug)]
pub(crate) struct Download {
    /// Where it is.
    url: &'static str,
    /// What it must be.
    sha256: Sha256,
}

impl Download {
    /// The file at `url`, which must be `sha256`, written in hex.
    ///
    /// # Errors
    ///
    /// When `sha256` is no SHA-256.
    pub(super) fn new(url: &'static str, sha256: &str) -> Result<Self> {
        Ok(Self { url, sha256: sha256.parse().with_context(|| format!("of {url}"))? })
    }

    /// Whether it is in `cache`: then nothing is fetched to read it.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        cache.has(self.sha256)
    }

    /// Its bytes, from `cache`, fetched where it is not there yet.
    ///
    /// # Errors
    ///
    /// When it cannot be fetched, or is another.
    pub(crate) fn fetch(&self, cache: &Cache) -> Result<Vec<u8>> {
        self.url.parse::<Address>()?.load(self.sha256, cache)
    }
}
