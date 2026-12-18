//! Where this program keeps what it fetches.

use std::{
    env,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use cacache::{Algorithm, Integrity, exists_sync, read_hash_sync, write_hash_sync};

use hash::Sha256;

/// The directory this program keeps what it fetches in, by its SHA-256: what is kept once is read
/// again without the network, and can be nothing else. Others keep what they make in it too.
#[derive(Clone, Debug)]
pub struct Cache(PathBuf);

impl Cache {
    /// The one of who runs it: in `XDG_CACHE_HOME`, else in `$HOME/.cache`.
    ///
    /// # Errors
    ///
    /// When neither says where.
    pub fn locate() -> Result<Self> {
        let home = || Some(PathBuf::from(env::var_os("HOME")?).join(".cache"));
        // One that is empty or relative is none: https://specifications.freedesktop.org/basedir-spec
        let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
        let cache = cache.filter(|cache| cache.is_absolute()).or_else(home);
        let cache = cache.context("neither XDG_CACHE_HOME nor HOME is set")?;
        Ok(Self(cache.join("opentyped/linter")))
    }

    /// Where it is.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.0
    }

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

    /// One in `directory`, which nobody else keeps in.
    #[cfg(test)]
    pub(crate) fn at(directory: PathBuf) -> Self {
        Self(directory)
    }

    /// Keeps `bytes`; what they are.
    ///
    /// # Errors
    ///
    /// When they cannot be written.
    pub fn keep(&self, bytes: &[u8]) -> Result<Sha256> {
        Ok(write_hash_sync(&self.0, bytes)?.to_hex().1.parse()?)
    }
}
