use std::{collections::BTreeMap, fs::File, io::Read as _, path::Path};

use anyhow::{Result, ensure};
use hash::Sha256;

pub(super) type Hashes = BTreeMap<String, String>;

pub(super) fn validate(path: &str) -> Result<()> {
    ensure!(
        path.len() <= 4096
            && !path.contains(['\\', ':'])
            && !path.chars().any(char::is_control)
            && path.split('/').all(|part| !part.is_empty()
                && !part.ends_with(['.', ' '])
                && !part.eq_ignore_ascii_case(".git")),
        "expected a repository-relative file path"
    );
    ensure!(!database(path), "cannot track a database");
    Ok(())
}

fn database(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.strip_prefix("arch/").is_some_and(|name| name.starts_with(crate::Store::FILE))
        || [".db", ".sqlite", ".sqlite3"].iter().any(|suffix| lower.ends_with(suffix))
}

// Resolve each component against the already opened directory. Never follow a
// replacement symlink or block on a FIFO between validation and hashing.
#[cfg(unix)]
fn open(root: &Path, path: &str) -> Result<File> {
    use rustix::fs::{Mode, OFlags, openat};
    use std::os::unix::fs::MetadataExt as _;
    let mut file = File::open(root)?;
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        let mut flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
        if parts.peek().is_some() {
            flags |= OFlags::DIRECTORY;
        }
        file = openat(&file, part, flags, Mode::empty()).map_err(std::io::Error::from)?.into();
    }
    ensure!(file.metadata()?.nlink() == 1, "hard link");
    Ok(file)
}

#[cfg(not(unix))]
fn open(root: &Path, path: &str) -> Result<File> {
    let mut local = root.to_path_buf();
    for part in path.split('/') {
        local.push(part);
        ensure!(!local.symlink_metadata()?.is_symlink(), "symbolic link");
    }
    ensure!(
        local.canonicalize()?.starts_with(root.canonicalize()?) && local.is_file(),
        "expected a local file"
    );
    Ok(File::open(local)?)
}

// Git can still list a tracked file after it was removed from the working tree.
// Only a missing path counts as absent. Unsafe paths must fail a new review.
pub(super) fn observed(root: &Path, path: &str) -> Option<String> {
    match read(root, path) {
        Ok(bytes) => Some(Sha256::of(&bytes).to_string()),
        Err(e)
            if e.downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            None
        }
        Err(_) => Some(String::new()),
    }
}

pub(super) fn read(root: &Path, path: &str) -> Result<Vec<u8>> {
    const LIMIT: u64 = 16 * 1024 * 1024;
    validate(path)?;
    let file = open(root, path)?;
    let metadata = file.metadata()?;
    ensure!(metadata.is_file() && metadata.len() <= LIMIT, "expected regular file up to 16 MiB");
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= LIMIT as usize && !bytes.starts_with(b"SQLite format 3\0"),
        "invalid tracked file"
    );
    Ok(bytes)
}
