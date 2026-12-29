//! Index freshness depends on first-party inputs, candidate file metadata,
//! the model, this program and its language definitions and readers.

use std::{fmt::Write as _, path::Path, time::UNIX_EPOCH};

use crate::storage::Storage;
use anyhow::{Context as _, Result};
use hash::Sha256;
use source::{Builtins, Entry, Languages};
use store::Fingerprint;

/// The fingerprint and graph use the same working tree inventory.
pub(crate) struct Inputs {
    /// Even an installed file can activate a language's installation rules.
    pub files: Vec<Entry>,
    pub model: bool,
    pub fingerprint: Fingerprint,
}

impl Inputs {
    pub(crate) fn capture(root: &Path, storage: &Storage, model: bool) -> Result<Self> {
        let files = storage.entries(root)?;
        let fingerprint = of(root, &files, model)?;
        Ok(Self { files, model, fingerprint })
    }
}

fn of(root: &Path, files: &[Entry], model: bool) -> Result<Fingerprint> {
    let readers = Builtins::reader_fingerprint(files)?;
    // Candidate paths are hashed below. Ignored markers can change just the excluded subset.
    let selection = Builtins::selection(files, root)?;
    let excluded = selection.left_out.iter().filter_map(Entry::file);
    let membership = Sha256::of_parts(excluded.map(str::as_bytes));
    // Rebuild older words-only snapshots once to discard unused cached vectors.
    let model = if model { "true" } else { "words-v2" };
    let mut all = format!(
        "{}\0{}\0{readers}\0{model}\0{membership}",
        env!("CARGO_PKG_VERSION"),
        Languages::fingerprint()
    );
    // Creation time survives in-place edits with restored modification times.
    // Keep one slot per selected path, empty for files the parser refuses.
    #[cfg(not(unix))]
    for path in &selection.read {
        all.push('\0');
        if let Some(bytes) = source::read_source(root, path)? {
            write!(all, "{}", Sha256::of(&bytes))?;
        }
    }
    drop(selection);
    for path in files.iter().map(ToString::to_string) {
        let file = root.join(&path).symlink_metadata().with_context(|| path.clone())?;
        let written = file.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
        write!(all, "\0{path}\0{}\0{}", file.len(), written.as_nanos())?;
        // With mtime restored, inode changes reveal replacements and ctime reveals edits.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            write!(all, ":{}:{}:{}:{}", file.dev(), file.ino(), file.ctime(), file.ctime_nsec())?;
        }
    }
    Ok(Fingerprint::from(Sha256::of(all.as_bytes()).to_string()))
}

#[test]
fn ignored_files_only_affect_freshness_when_membership_changes() -> Result<()> {
    use std::fs;

    let root = std::env::temp_dir().join(format!("stopslop-membership-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("env"))?;
    fs::create_dir(root.join("node_modules"))?;
    let paths = ["env/notes.txt", "node_modules/a.js", "node_modules/b.py"];
    for path in paths {
        fs::write(root.join(path), "")?;
    }
    let files = paths.map(|path| Entry::File(path.into()));
    let fingerprint = || of(&root, &files, false);
    let initial = fingerprint()?;
    fs::write(root.join("node_modules/pyvenv.cfg"), "")?;
    fs::write(root.join("env/ignored.txt"), "")?;
    assert_eq!(fingerprint()?, initial);

    let marker = root.join("env/pyvenv.cfg");
    fs::write(&marker, "")?;
    let installed = fingerprint()?;
    assert_ne!(installed, initial);
    fs::write(&marker, "new contents")?;
    assert_eq!(fingerprint()?, installed);
    fs::remove_file(marker)?;
    assert_eq!(fingerprint()?, initial);
    fs::remove_dir_all(root)?;
    Ok(())
}
