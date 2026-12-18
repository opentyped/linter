//! What was fetched, kept by its SHA-256.

use std::path::PathBuf;

use anyhow::Result;
use cacache::{Algorithm, Integrity, exists_sync, read_hash_sync, write_hash_sync};

use super::{Cache, Sha256};

/// What was fetched, kept in a cache by its SHA-256: what is kept once is read again without the
/// network, and can be nothing else.
pub struct Store(PathBuf);

impl Store {
    /// Whether what is `sha256` is kept.
    #[must_use]
    pub fn has(&self, sha256: Sha256) -> bool {
        let wanted = Integrity::from_hex(sha256.to_string(), Algorithm::Sha256);
        wanted.is_ok_and(|wanted| exists_sync(&self.0, &wanted))
    }

    /// What is kept as `sha256`.
    ///
    /// # Errors
    ///
    /// When it is not kept, or is kept damaged.
    pub fn get(&self, sha256: Sha256) -> Result<Vec<u8>> {
        let wanted = Integrity::from_hex(sha256.to_string(), Algorithm::Sha256)?;
        Ok(read_hash_sync(&self.0, &wanted)?)
    }

    /// Keeps `bytes`; what they are.
    ///
    /// # Errors
    ///
    /// When they cannot be written.
    pub fn keep(&self, bytes: &[u8]) -> Result<Sha256> {
        write_hash_sync(&self.0, bytes)?.to_hex().1.parse()
    }
}

/// The one in `cache`.
impl From<&Cache> for Store {
    fn from(cache: &Cache) -> Self {
        Self(cache.directory().to_owned())
    }
}
