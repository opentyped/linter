//! What URLs answered, kept by its SHA-256: what was fetched once is read again without the
//! network, and can be nothing else.

use std::{path::PathBuf, time::Duration};

use anyhow::{Context as _, Result, ensure};
use cacache::{Algorithm, Integrity, read_hash_sync, write_hash_sync};

/// The largest file worth downloading.
const LIMIT: u64 = 64 * 1024 * 1024;

/// How long a download may take.
const PATIENCE: Duration = Duration::from_mins(1);

/// Whether `module` is a URL; a path otherwise.
pub(crate) fn is_remote(module: &str) -> bool {
    module.starts_with("https://")
}

/// The SHA-256 of `bytes`, in hex.
pub(crate) fn digest(bytes: &[u8]) -> String {
    Integrity::from(bytes).to_hex().1
}

/// Downloads, in a directory.
pub(crate) struct Cache(pub(crate) PathBuf);

impl Cache {
    /// The bytes of `url`, which must be `sha256`: kept ones, or downloaded.
    pub(crate) fn get(&self, url: &str, sha256: &str) -> Result<Vec<u8>> {
        let wanted = Integrity::from_hex(sha256, Algorithm::Sha256)?;
        if let Ok(bytes) = read_hash_sync(&self.0, &wanted) {
            return Ok(bytes);
        }
        let found = self.download(url)?;
        ensure!(found == sha256, "{url} changed: expected sha256 {sha256}, found {found}");
        Ok(read_hash_sync(&self.0, &wanted)?)
    }

    /// Downloads `url` and keeps it; its SHA-256.
    pub(crate) fn download(&self, url: &str) -> Result<String> {
        let request = ureq::get(url).config().timeout_global(Some(PATIENCE)).build();
        let mut response = request.call().with_context(|| format!("downloading {url}"))?;
        let body = response.body_mut().with_config().limit(LIMIT);
        let bytes = body.read_to_vec().with_context(|| format!("downloading {url}"))?;
        Ok(write_hash_sync(&self.0, bytes)?.to_hex().1)
    }
}
