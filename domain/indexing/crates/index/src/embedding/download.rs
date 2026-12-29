use anyhow::{Context as _, Result};
use download::{Address, Cache};
use hash::Sha256;

/// One of a model's files, to be downloaded: where it is fetched from, and what it must be.
#[derive(Debug)]
pub(crate) struct Download {
    /// Where it is.
    url: String,
    /// What it must be.
    sha256: Sha256,
}

impl Download {
    /// The file at `url`, which must be `sha256`, written in hex.
    ///
    /// # Errors
    ///
    /// When `sha256` is no SHA-256.
    pub(super) fn new(url: impl Into<String>, sha256: &str) -> Result<Self> {
        let url = url.into();
        let sha256 = sha256.parse().with_context(|| format!("of {url}"))?;
        Ok(Self { url, sha256 })
    }

    /// Whether it is in `cache`: then nothing is fetched to read it.
    pub(crate) fn is_kept(&self, cache: &Cache) -> bool {
        cache.has(self.sha256)
    }

    /// Ordinary queries must never fetch model data on a cache miss.
    pub(super) fn cached(&self, cache: &Cache) -> Result<Vec<u8>> {
        cache.get(self.sha256).context(error::Error::unavailable(
            "Cannot read the cached search model. Run `stopslop search init` to restore it.",
        ))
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

#[cfg(test)]
mod tests {
    use super::{Cache, Download, Sha256};
    use anyhow::Result;

    #[test]
    fn cache_miss_reports_recovery_without_resolving_the_url() -> Result<()> {
        let digest = Sha256::of(b"absent test model part").to_string();
        let part = Download::new("not a download address", &digest)?;
        let failure = error::Error::from(part.cached(&Cache::locate()?).unwrap_err());
        assert_eq!(failure.kind, error::Kind::Unavailable);
        assert!(failure.to_string().contains("stopslop search init"));
        Ok(())
    }
}
