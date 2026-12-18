use std::{fmt::Write as _, path::Path, time::UNIX_EPOCH};

use anyhow::{Context as _, Result};
use source::{Builtins, Entry, Sha256};

/// What the code was as of one reading: which files there are, how large each is and when it was written, whether
/// the model is there, and this program with the languages it knows. Where it differs, the code is read again.
pub(crate) struct Fingerprint(String);

impl Fingerprint {
    /// The one of `files`, by their paths from `root`, as they are now, and of whether the model is there
    /// (`model`).
    ///
    /// # Errors
    ///
    /// When a file cannot be looked at.
    pub(crate) fn of(root: &Path, files: &[Entry], model: bool) -> Result<Self> {
        // linter:allow once -- what builds this has it from there
        let mut all =
            format!("{}\0{}\0{model}", env!("CARGO_PKG_VERSION"), Builtins::fingerprint());
        for path in files.iter().map(ToString::to_string) {
            let file = root.join(&path).symlink_metadata().with_context(|| path.clone())?;
            let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
            write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
        }
        Ok(Self(Sha256::of(all.as_bytes()).to_string()))
    }
}

impl AsRef<str> for Fingerprint {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
