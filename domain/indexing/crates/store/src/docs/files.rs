use std::{collections::BTreeMap, fs::File, io::Read as _, path::Path};

use super::rejection::Rejection;
use anyhow::{Result, ensure};
use error::Kind;
use hash::Sha256;

pub(super) type Hashes = BTreeMap<String, String>;

pub(super) fn field(index: usize) -> String {
    format!("files[{index}]")
}

pub(super) fn at(cause: impl Into<error::Error>, field: impl Into<String>) -> error::Error {
    let failure = cause.into();
    let message = failure.message.clone();
    failure.field(field, message)
}

pub(super) fn validate(path: &str) -> Result<()> {
    ensure!(
        path.len() <= 4096
            && !path.contains(['\\', ':'])
            && !path.chars().any(char::is_control)
            && path.split('/').all(valid_component),
        Kind::InvalidArgument.message("expected a repository-relative file path")
    );
    ensure!(
        !crate::local::is_internal(Path::new(path)),
        error::Error::from(Rejection::InternalFile)
    );
    ensure!(!database(path), Kind::InvalidArgument.message("cannot track a database"));
    Ok(())
}

fn valid_component(part: &str) -> bool {
    !part.is_empty() && !part.ends_with(['.', ' ']) && !part.eq_ignore_ascii_case(".git")
}

fn database(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".db", ".sqlite", ".sqlite3"].iter().any(|suffix| lower.ends_with(suffix))
}

// Resolve each component against the already opened directory. Never follow a
// replacement symlink or block on a FIFO between validation and hashing.
#[cfg(unix)]
fn open(root: &Path, path: &str) -> Result<File> {
    use std::os::unix::fs::MetadataExt as _;
    let mut file = File::open(root)?;
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        file = open_component(&file, part, parts.peek().is_some())?;
    }
    ensure!(file.metadata()?.nlink() == 1, Kind::FailedPrecondition.message("hard link"));
    Ok(file)
}

#[cfg(unix)]
fn open_component(parent: &File, part: &str, directory: bool) -> Result<File> {
    use rustix::fs::{Mode, OFlags, openat};
    let mut flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    if directory {
        flags |= OFlags::DIRECTORY;
    }
    let fd = openat(parent, part, flags, Mode::empty()).map_err(open_error)?;
    Ok(fd.into())
}

#[cfg(unix)]
fn open_error(errno: rustix::io::Errno) -> anyhow::Error {
    if errno == rustix::io::Errno::LOOP {
        anyhow::Error::new(errno).context(Kind::FailedPrecondition.message("symbolic link"))
    } else {
        std::io::Error::from(errno).into()
    }
}

#[cfg(not(unix))]
fn open(root: &Path, path: &str) -> Result<File> {
    let mut local = root.to_path_buf();
    for part in path.split('/') {
        local.push(part);
        ensure!(
            !local.symlink_metadata()?.is_symlink(),
            Kind::FailedPrecondition.message("symbolic link")
        );
    }
    ensure!(
        local.canonicalize()?.starts_with(root.canonicalize()?) && local.is_file(),
        Kind::FailedPrecondition.message("expected a local file")
    );
    Ok(File::open(local)?)
}

// Git can still list a tracked file after it was removed from the working tree.
// Only a missing path counts as absent. Unsafe paths must fail a new review.
pub(super) fn observed(root: &Path, path: &str) -> Result<Option<String>> {
    match read(root, path) {
        Ok(bytes) => Ok(Some(Sha256::of(&bytes).to_string())),
        Err(error) => observation_error(error),
    }
}

fn observation_error(error: anyhow::Error) -> Result<Option<String>> {
    use std::io::{Error, ErrorKind};
    match error.downcast_ref::<Error>().map(Error::kind) {
        Some(ErrorKind::NotFound) => Ok(None),
        Some(ErrorKind::PermissionDenied) => {
            Err(error.context(Kind::PermissionDenied.message("cannot read tracked file")))
        }
        Some(ErrorKind::NotADirectory | ErrorKind::InvalidInput) => {
            Err(error.context(Kind::FailedPrecondition.message("unsafe tracked file path")))
        }
        _ => Err(error),
    }
}

const LIMIT: u64 = 16 * 1024 * 1024;

fn read(root: &Path, path: &str) -> Result<Vec<u8>> {
    validate(path)?;
    let file = open(root, path)?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= LIMIT,
        Kind::FailedPrecondition.message("expected regular file up to 16 MiB")
    );
    read_contents(file)
}

fn read_contents(file: File) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= LIMIT as usize && !bytes.starts_with(b"SQLite format 3\0"),
        Kind::FailedPrecondition.message("invalid tracked file")
    );
    Ok(bytes)
}
