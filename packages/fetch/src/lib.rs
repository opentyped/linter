//! Files by path or URL. What a URL answers is kept by its SHA-256, so what was fetched
//! once is read again without the network, and can be nothing else.

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use anyhow::{Context as _, Result, ensure};
use sha2::{Digest as _, Sha256};

/// The largest file worth downloading.
const LIMIT: u64 = 64 * 1024 * 1024;

/// Whether `location` is a URL; a path otherwise.
#[must_use]
pub fn is_remote(location: &str) -> bool {
    location.starts_with("https://")
}

/// The SHA-256 of `bytes`, in hex.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().fold(String::with_capacity(64), |mut text, byte| {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// Downloads, one file per SHA-256.
pub struct Cache {
    directory: PathBuf,
}

/// What a URL answered.
pub struct Download {
    /// All of it.
    pub bytes: Vec<u8>,
    /// Its SHA-256, in hex.
    pub sha256: String,
}

impl Cache {
    /// The downloads kept in `directory`, made when the first one is.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self { directory: directory.into() }
    }

    /// The bytes of `url`, which must be `sha256`: kept ones, or downloaded.
    ///
    /// # Errors
    ///
    /// When the download fails or is something else than `sha256`.
    pub fn get(&self, url: &str, sha256: &str) -> Result<Vec<u8>> {
        if let Ok(bytes) = fs::read(self.path(sha256))
            && digest(&bytes) == sha256
        {
            return Ok(bytes);
        }
        let download = self.download(url)?;
        let found = &download.sha256;
        ensure!(found == sha256, "{url} changed: expected sha256 {sha256}, found {found}");
        Ok(download.bytes)
    }

    /// Downloads `url` and keeps it.
    ///
    /// # Errors
    ///
    /// When it does not answer, is too large, or cannot be kept.
    pub fn download(&self, url: &str) -> Result<Download> {
        let mut response = ureq::get(url).call().with_context(|| format!("downloading {url}"))?;
        let body = response.body_mut().with_config().limit(LIMIT);
        let bytes = body.read_to_vec().with_context(|| format!("downloading {url}"))?;
        let sha256 = digest(&bytes);
        fs::create_dir_all(&self.directory)?;
        write(&self.path(&sha256), &bytes)?;
        Ok(Download { bytes, sha256 })
    }

    fn path(&self, sha256: &str) -> PathBuf {
        self.directory.join(sha256)
    }
}

/// Writes beside and renames, so that nobody reads half a file.
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    static WRITES: AtomicUsize = AtomicUsize::new(0);
    let (process, write) = (std::process::id(), WRITES.fetch_add(1, Ordering::Relaxed));
    let partial = path.with_extension(format!("{process}-{write}"));
    fs::write(&partial, bytes)?;
    fs::rename(&partial, path).with_context(|| format!("writing {}", path.display()))
}
