//! How the fingerprint of the code is taken: which files there are, file identity, size and timestamps,
//! whether the model is there, and this program with the languages it knows.

use std::{fmt::Write as _, path::Path, time::UNIX_EPOCH};

use crate::storage::Storage;
use anyhow::{Context as _, Result};
use hash::Sha256;
use source::{Builtins, Entry, Languages, Repository};
use store::Fingerprint;

/// File membership and its fingerprint must come from the same enumeration.
pub(crate) struct Inputs {
    pub files: Vec<Entry>,
    pub model: bool,
    pub fingerprint: Fingerprint,
}

impl Inputs {
    pub(crate) fn capture(root: &Path, storage: &Storage, model: bool) -> Result<Self> {
        let mut files = Repository::open(root)?.entries(root)?.all;
        files.retain(|entry| entry.file().is_none_or(|path| !storage.holds(Path::new(path))));
        let fingerprint = of(root, &files, model)?;
        Ok(Self { files, model, fingerprint })
    }
}

fn of(root: &Path, files: &[Entry], model: bool) -> Result<Fingerprint> {
    let readers = Builtins::reader_fingerprint(files)?;
    // Rebuild older words-only snapshots once to discard unused cached vectors.
    let model = if model { "true" } else { "words-v2" };
    // linter:allow once -- what builds this has it from there
    let mut all =
        format!("{}\0{}\0{readers}\0{model}", env!("CARGO_PKG_VERSION"), Languages::fingerprint());
    for path in files.iter().map(ToString::to_string) {
        let file = root.join(&path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
        // A replacement can preserve both length and modification time.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            write!(all, ":{}:{}:{}:{}", file.dev(), file.ino(), file.ctime(), file.ctime_nsec())?;
        }
        #[cfg(not(unix))]
        if let Ok(created) = file.created() {
            write!(all, ":{created:?}")?;
        }
    }
    Ok(Fingerprint::from(Sha256::of(all.as_bytes()).to_string()))
}
