//! Project source eligible for document links and annotation ranges.
pub(crate) use crate::folders::validate_file as validate;
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use hash::Sha256;
use io::RootedError;
use std::{io::ErrorKind, path::Path};

// Compare the destination even before it exists. Root reviews exclude project resources.
pub(crate) fn reject_self_link(resource: &str, path: &str, directory: bool) -> error::Result<()> {
    let linked = if directory {
        Path::new(resource)
            .ancestors()
            .skip(1)
            .filter_map(Path::to_str)
            .any(|parent| parent.eq_ignore_ascii_case(path))
    } else {
        resource.eq_ignore_ascii_case(path)
    };
    if linked {
        return Err(Error::invalid_argument("a resource cannot track itself")
            .with_reason("self_reference")
            .with("path", path));
    }
    Ok(())
}

// A review of the project root must not hash its own Markdown or annotation.
// Versioned project resources can still be selected explicitly.
pub(crate) fn members<'a>(
    files: &'a crate::folders::Folders,
    folder: &'a str,
) -> impl Iterator<Item = &'a String> {
    files
        .members(folder)
        .filter(move |file| folder != "." || !Path::new(file).starts_with(crate::local::PROJECT))
}

// The membership iterator is sorted by repository path. Frame paths and full
// file digests separately so a rename changes the directory revision.
pub(crate) fn directory_digest<'a>(
    files: &crate::folders::Folders,
    folder: &str,
    revision: impl Fn(&str) -> Option<&'a [u8]>,
) -> Option<String> {
    let mut parts = members(files, folder)
        .filter_map(|path| Some([path.as_bytes(), revision(path)?]))
        .peekable();
    parts.peek()?;
    Some(Sha256::of_parts(parts.flatten()).to_string())
}

pub(crate) fn missing() -> Error {
    Error::not_found("linked file not found").with_reason("missing_file")
}

// Git can still list a tracked file after it was removed from the working tree.
// Only a missing path counts as absent. Unsafe paths must fail a new review.
pub(crate) fn observed(root: &Path, path: &str) -> Result<Option<String>> {
    Ok(source(root, path)?.map(|bytes| Sha256::of(&bytes).to_string()))
}

/// Read the same validated bytes used to hash a tracked file.
pub(crate) fn read(root: &Path, path: &str) -> Result<Vec<u8>> {
    source(root, path)?.with_context(|| missing().with("path", path))
}

const LIMIT: u64 = 16 * 1024 * 1024;

fn source(root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
    validate(path)?;
    let bytes = match io::read_rooted(root, path, LIMIT) {
        Ok(bytes) => bytes,
        Err(RootedError::Io(error)) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(read_error(error)),
    };
    ensure!(
        !bytes.starts_with(b"SQLite format 3\0"),
        Kind::FailedPrecondition.message("invalid tracked file")
    );
    Ok(Some(bytes))
}

fn read_error(error: RootedError) -> anyhow::Error {
    let message = match error {
        RootedError::Io(cause) => return io_error(cause),
        RootedError::SymbolicLink | RootedError::HardLink | RootedError::NotLocal => {
            error.to_string()
        }
        RootedError::NotRegular | RootedError::TooLarge => {
            "expected regular file up to 16 MiB".into()
        }
        RootedError::LimitExceeded => "invalid tracked file".into(),
    };
    anyhow::Error::new(error).context(Kind::FailedPrecondition.message(message))
}

fn io_error(error: std::io::Error) -> anyhow::Error {
    let public = match error.kind() {
        ErrorKind::PermissionDenied => Kind::PermissionDenied.message("cannot read tracked file"),
        ErrorKind::NotADirectory | ErrorKind::InvalidInput => {
            Kind::FailedPrecondition.message("unsafe tracked file path")
        }
        _ => return error.into(),
    };
    anyhow::Error::new(error).context(public)
}

#[cfg(test)]
mod tests {
    use super::{ErrorKind, Kind, Result, RootedError, Sha256, observed, read, read_error};
    use error::Error;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn hashes_source_bytes() -> Result<()> {
        let root = tempdir()?;
        let bytes = b"\xff\0source";
        fs::write(root.path().join("file"), bytes)?;
        assert_eq!(read(root.path(), "file")?, bytes);
        assert_eq!(observed(root.path(), "file")?, Some(Sha256::of(bytes).to_string()));
        Ok(())
    }

    #[test]
    fn missing_source() -> Result<()> {
        let root = tempdir()?;
        assert_eq!(observed(root.path(), "missing")?, None);
        let error = Error::from(read(root.path(), "missing").unwrap_err());
        assert_eq!(error.kind, Kind::NotFound);
        assert_eq!(error.reason.as_deref(), Some("missing_file"));
        assert_eq!(error.details.metadata["path"], "missing");
        Ok(())
    }

    #[test]
    fn rejects_unsafe_sources() -> Result<()> {
        let root = tempdir()?;
        for path in ["../file", ".git/HEAD", ".Stopslop/LOCAL/UI.JSON", "file.SQLITE3"] {
            let failure = Error::from(read(root.path(), path).unwrap_err());
            assert_eq!(failure.kind, Kind::InvalidArgument, "{path}");
        }
        fs::write(root.path().join("file"), b"SQLite format 3\0header")?;
        let failure = Error::from(observed(root.path(), "file").unwrap_err());
        assert_eq!(failure.kind, Kind::FailedPrecondition);
        assert_eq!(failure.message, "invalid tracked file");
        Ok(())
    }

    #[test]
    fn preserves_refusal_messages() {
        for cause in [RootedError::SymbolicLink, RootedError::HardLink, RootedError::NotLocal] {
            let message = cause.to_string();
            let failure = Error::from(read_error(cause));
            assert_eq!(failure.kind, Kind::FailedPrecondition);
            assert_eq!(failure.message, message);
        }
    }

    #[test]
    fn keeps_io_causes() {
        for (kind, expected) in [
            (ErrorKind::PermissionDenied, Kind::PermissionDenied),
            (ErrorKind::NotADirectory, Kind::FailedPrecondition),
            (ErrorKind::InvalidInput, Kind::FailedPrecondition),
            (ErrorKind::Other, Kind::Internal),
        ] {
            let cause = std::io::Error::new(kind, "private");
            let failure = Error::from(read_error(RootedError::Io(cause)));
            assert_eq!(failure.kind, expected);
            assert!(!failure.message.contains("private"));
            assert_eq!(failure.find::<std::io::Error>().map(std::io::Error::kind), Some(kind));
        }
    }
}
