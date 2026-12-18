//! How the fingerprint of the code is taken: which files there are, how large each is and when it was written,
//! whether the model is there, and this program with the languages it knows.

use std::{fmt::Write as _, path::Path, time::UNIX_EPOCH};

use anyhow::{Context as _, Result};
use download::Sha256;
use source::{Entry, Languages};
use store::Fingerprint;

/// The one of `files`, by their paths from `root`, as they are now, and of whether the model is there (`model`).
///
/// # Errors
///
/// When a file cannot be looked at.
pub(crate) fn of(root: &Path, files: &[Entry], model: bool) -> Result<Fingerprint> {
    // linter:allow once -- what builds this has it from there
    let mut all = format!("{}\0{}\0{model}", env!("CARGO_PKG_VERSION"), Languages::fingerprint());
    for path in files.iter().map(ToString::to_string) {
        let file = root.join(&path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
    }
    Ok(Fingerprint::from(Sha256::of(all.as_bytes()).to_string()))
}
