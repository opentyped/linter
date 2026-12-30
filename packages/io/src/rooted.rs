use super::input::{self, InputError};
use std::{
    fmt,
    fs::File,
    io::{Error, ErrorKind, Read},
    path::Path,
};

/// Why a file could not be read beneath a directory.
#[derive(Debug)]
pub enum RootedError {
    /// An underlying filesystem error, including a missing path.
    Io(Error),
    /// A path component was a symbolic link.
    SymbolicLink,
    /// The open file did not have exactly one link.
    HardLink,
    /// The path did not resolve to a local file beneath the root.
    NotLocal,
    /// The opened file was not regular.
    NotRegular,
    /// The reported file size exceeded the limit.
    TooLarge,
    /// More bytes were read than the limit allowed despite the reported size.
    LimitExceeded,
}

impl fmt::Display for RootedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Io(error) => return error.fmt(f),
            Self::SymbolicLink => "symbolic link",
            Self::HardLink => "hard link",
            Self::NotLocal => "expected a local file",
            Self::NotRegular => "expected a regular file",
            Self::TooLarge => "file size exceeds limit",
            Self::LimitExceeded => "file contents exceed limit",
        })
    }
}

impl std::error::Error for RootedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            #[cfg(unix)]
            Self::SymbolicLink => Some(&rustix::io::Errno::LOOP),
            _ => None,
        }
    }
}

impl From<Error> for RootedError {
    fn from(error: Error) -> Self {
        Self::Io(error)
    }
}

/// Read a regular file beneath a trusted directory, up to `limit` bytes.
/// The path must consist of slash-separated names without drive prefixes or traversal.
/// Unix opens each component relative to its parent without following links and
/// requires a single hard link. Other systems check links and containment before
/// opening and require the directory tree to remain stable during those checks.
///
/// # Errors
///
/// Returns the filesystem error or the check that refused the path or file.
pub fn read_rooted(root: &Path, path: &str, limit: u64) -> Result<Vec<u8>, RootedError> {
    if path.contains(['\\', ':', '\0']) || path.split('/').any(|s| matches!(s, "" | "." | "..")) {
        return Err(Error::from(ErrorKind::InvalidInput).into());
    }
    let file = open(root, path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(RootedError::NotRegular);
    }
    if metadata.len() > limit {
        return Err(RootedError::TooLarge);
    }
    bounded(file, limit)
}

fn bounded(input: impl Read, limit: u64) -> Result<Vec<u8>, RootedError> {
    input::bounded(input, limit).map_err(|why| match why {
        InputError::Read(e) | InputError::Open(e) => RootedError::Io(e),
        InputError::Limit => RootedError::LimitExceeded,
    })
}

#[cfg(unix)]
fn open(root: &Path, path: &str) -> Result<File, RootedError> {
    use std::os::unix::fs::MetadataExt as _;
    let mut file = File::open(root)?;
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        file = open_component(&file, part, parts.peek().is_some())?;
    }
    if file.metadata()?.nlink() != 1 {
        return Err(RootedError::HardLink);
    }
    Ok(file)
}

// Anchor each lookup to the open parent. A substituted FIFO must not block the open.
#[cfg(unix)]
fn open_component(parent: &File, part: &str, directory: bool) -> Result<File, RootedError> {
    use rustix::fs::{Mode, OFlags, openat};
    let mut flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    if directory {
        flags |= OFlags::DIRECTORY;
    }
    match openat(parent, part, flags, Mode::empty()) {
        Ok(fd) => Ok(fd.into()),
        Err(rustix::io::Errno::LOOP) => Err(RootedError::SymbolicLink),
        Err(errno) => Err(Error::from(errno).into()),
    }
}

#[cfg(not(unix))]
fn open(root: &Path, path: &str) -> Result<File, RootedError> {
    let mut local = root.to_path_buf();
    for part in path.split('/') {
        local.push(part);
        if local.symlink_metadata()?.is_symlink() {
            return Err(RootedError::SymbolicLink);
        }
    }
    if !local.canonicalize()?.starts_with(root.canonicalize()?) || !local.is_file() {
        return Err(RootedError::NotLocal);
    }
    Ok(File::open(local)?)
}

#[cfg(test)]
mod tests {
    use super::{ErrorKind, RootedError, bounded, read_rooted};
    use std::fs;
    use tempfile::tempdir;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn reads_exact_limit() -> TestResult {
        let root = tempdir()?;
        fs::create_dir(root.path().join("dir"))?;
        fs::write(root.path().join("dir/file"), b"\xff\0x")?;
        fs::write(root.path().join("empty"), [])?;
        assert_eq!(read_rooted(root.path(), "dir/file", 3)?, b"\xff\0x");
        assert!(matches!(read_rooted(root.path(), "dir/file", 2), Err(RootedError::TooLarge)));
        assert!(read_rooted(root.path(), "empty", 0)?.is_empty());
        Ok(())
    }

    #[test]
    fn bounds_actual_bytes() -> TestResult {
        let mut input = b"abcde".as_slice();
        assert!(matches!(bounded(&mut input, 2), Err(RootedError::LimitExceeded)));
        assert_eq!(input, b"de");
        assert_eq!(bounded(input, u64::MAX)?, b"de");
        Ok(())
    }

    #[test]
    fn rejects_traversal() -> TestResult {
        let root = tempdir()?;
        for path in ["", ".", "..", "/a", "a/", "a//b", "a/./b", "a/../b", "a\\b", "a/C:x", "a\0"] {
            assert!(
                matches!(read_rooted(root.path(), path, 1),
                    Err(RootedError::Io(e)) if e.kind() == ErrorKind::InvalidInput
                ),
                "{path:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn distinguishes_missing_files() -> TestResult {
        let root = tempdir()?;
        fs::create_dir(root.path().join("dir"))?;
        assert!(matches!(read_rooted(root.path(), "dir/missing", 1),
            Err(RootedError::Io(e)) if e.kind() == ErrorKind::NotFound
        ));
        assert!(matches!(
            read_rooted(root.path(), "dir", 1),
            Err(RootedError::NotRegular | RootedError::NotLocal | RootedError::HardLink)
        ));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symbolic_links() -> TestResult {
        use std::os::unix::fs::symlink;
        let root = tempdir()?;
        fs::create_dir(root.path().join("dir"))?;
        fs::write(root.path().join("dir/file"), "x")?;
        symlink("dir", root.path().join("alias"))?;
        symlink("dir/file", root.path().join("link"))?;
        symlink("missing", root.path().join("dangling"))?;
        for path in ["link", "dangling", "alias/file"] {
            match read_rooted(root.path(), path, 1) {
                Err(RootedError::SymbolicLink) => {}
                Err(RootedError::Io(e)) if path == "alias/file" => {
                    assert_eq!(e.kind(), ErrorKind::NotADirectory);
                }
                other => return Err(format!("unexpected result for {path}: {other:?}").into()),
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_hard_links() -> TestResult {
        let root = tempdir()?;
        let file = root.path().join("file");
        fs::write(&file, "x")?;
        fs::hard_link(file, root.path().join("alias"))?;
        assert!(matches!(read_rooted(root.path(), "file", 1), Err(RootedError::HardLink)));
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rejects_fifo() -> TestResult {
        use rustix::fs::{CWD, Mode, mkfifoat};
        let root = tempdir()?;
        mkfifoat(CWD, root.path().join("pipe"), Mode::RUSR | Mode::WUSR)?;
        assert!(matches!(read_rooted(root.path(), "pipe", 1), Err(RootedError::NotRegular)));
        Ok(())
    }
}
