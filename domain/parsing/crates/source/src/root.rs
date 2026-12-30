//! The directory the paths of who asks are said from.

use std::{
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use error::Kind;
use io::RootedError;
use position::Lines;
use wasm::module::Pin;

use crate::{Excerpt, Repository};

/// The directory the paths of who asks are said from, and where in it they are.
#[derive(Debug)]
pub struct Root {
    /// Where it is.
    pub directory: PathBuf,
    /// Where who asks is.
    pub here: PathBuf,
}

impl Root {
    /// Resolve the requested project directory before looking for repository or workflow markers.
    ///
    /// # Errors
    ///
    /// When the path is inaccessible or does not name a directory.
    pub fn resolve(path: &Path) -> Result<PathBuf> {
        let here = path.canonicalize().map_err(directory_error)?;
        let metadata = here.metadata().map_err(directory_error)?;
        ensure!(metadata.is_dir(), directory_error(ErrorKind::NotADirectory.into()));
        Ok(here)
    }

    /// The nearest directory above `here`, or that itself, that `is` one: in the same Git
    /// repository, as what is around one is another's.
    ///
    /// # Errors
    ///
    /// When `here` cannot be read as a directory.
    pub fn nearest(here: &Path, is: impl Fn(&Path) -> bool) -> Result<Option<Self>> {
        let here = Self::resolve(here)?;
        // What is in no repository has no edge.
        let repository = Repository::open(&here).ok();
        Ok(Self::within(here, repository.as_ref().map(Repository::top), is))
    }

    /// The nearest matching directory within the working tree, or its top.
    ///
    /// # Errors
    ///
    /// When `here` is not a directory in a Git working tree.
    pub fn repository(here: &Path, is: impl Fn(&Path) -> bool) -> Result<Self> {
        let here = Self::resolve(here)?;
        let repository = Repository::open(&here)?;
        let top = repository.top();
        Self::within(here, Some(top), |above| above == top || is(above))
            .context(Kind::InvalidArgument.message("provide a directory inside the working tree"))
    }

    /// Search ancestors up to and including the repository boundary, if known.
    fn within(here: PathBuf, top: Option<&Path>, is: impl Fn(&Path) -> bool) -> Option<Self> {
        let mut inside =
            here.ancestors().take_while(|above| top.is_none_or(|top| above.starts_with(top)));
        let directory = inside.find(|above| is(above))?.to_owned();
        Some(Self { directory, here })
    }

    /// The path from it of what is at `said`, as written where who asks is.
    ///
    /// # Errors
    ///
    /// When that is not in it.
    pub fn path(&self, said: &str) -> Result<String> {
        let mut full = PathBuf::new();
        for part in self.here.join(said).components() {
            match part {
                Component::ParentDir => drop(full.pop()),
                Component::CurDir => {}
                _ => full.push(part),
            }
        }
        let inside = full.strip_prefix(&self.directory);
        let inside = inside
            .context(Kind::InvalidArgument.message("provide a path within the repository"))?;
        Ok(inside
            .to_str()
            .context(Kind::InvalidArgument.message("repository path must be UTF-8"))?
            .to_owned())
    }

    /// The same, of something that is there.
    ///
    /// # Errors
    ///
    /// When it is not.
    pub fn existing(&self, said: &str) -> Result<String> {
        let inside = self.path(said)?;
        let exists =
            self.directory.join(&inside).try_exists().map_err(|e| read_error(e, &inside))?;
        ensure!(exists, Kind::NotFound.message(format!("there is no {inside}")));
        Ok(inside)
    }

    /// The bytes of a regular file at `path` beneath this root, without following links.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        read_source(&self.directory, path)?.with_context(|| {
            Kind::FailedPrecondition
                .message(format!("expected a regular file without links at `{path}`"))
        })
    }

    /// Load a module locally or from its pinned address. A nested worktree may
    /// borrow a missing build from the checkout containing it.
    ///
    /// # Errors
    ///
    /// When the module cannot be read or its digest does not match.
    pub fn load_module(&self, pin: &Pin, cache: &Cache) -> Result<Vec<u8>> {
        let loaded = pin.load(&self.directory, cache);
        let (Pin::File { path, sha256 }, Err(cause)) = (pin, &loaded) else { return loaded };
        let missing = cause.downcast_ref::<std::io::Error>();
        if missing.is_some_and(|e| e.kind() == ErrorKind::NotFound)
            && let Some((top, file)) = Repository::worktree_build(&self.directory, path)
            && let Some(bytes) = read_source(&top, &file)?
        {
            if let Some(digest) = sha256 {
                digest.check(&bytes).with_context(|| path.clone())?;
            }
            return Ok(bytes);
        }
        loaded
    }

    /// The text of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read, or is not UTF-8.
    pub fn text(&self, path: &str) -> Result<String> {
        String::from_utf8(self.read(path)?)
            .with_context(|| Kind::InvalidArgument.message(format!("{path} is not UTF-8")))
    }

    /// The `lines` of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn lines(&self, path: &str, lines: Lines) -> Result<Excerpt> {
        Ok(Excerpt::of(&String::from_utf8_lossy(&self.read(path)?), lines))
    }
}

/// Read parser input without following links. A refused path has no source to index.
/// Full parsing has no excerpt size limit and accepts non-UTF-8 input.
///
/// # Errors
///
/// Missing or inaccessible files retain the underlying filesystem error.
pub fn read_source(root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
    match io::read_rooted(root, path, u64::MAX) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(RootedError::Io(error)) if !refused(error.kind()) => Err(read_error(error, path)),
        Err(_) => Ok(None),
    }
}

// Unix can report a link in a parent component as ENOTDIR.
fn refused(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::NotADirectory | ErrorKind::InvalidInput)
}

/// A required package input cannot be skipped. Listing attaches only its relative path.
pub(super) fn package_error(cause: anyhow::Error) -> anyhow::Error {
    let kind = match cause.downcast_ref::<RootedError>() {
        Some(RootedError::Io(error)) if !refused(error.kind()) => read_kind(error.kind()),
        Some(_) => Kind::FailedPrecondition,
        None => return cause,
    };
    let message = match kind {
        Kind::Internal => return cause,
        Kind::FailedPrecondition => {
            format!("expected a regular package file without links at `{cause}`")
        }
        _ => format!("cannot read package file `{cause}`"),
    };
    cause.context(kind.message(message))
}

fn directory_error(error: std::io::Error) -> anyhow::Error {
    let kind = read_kind(error.kind());
    let message = match kind {
        Kind::NotFound => "Project directory does not exist. Select an existing directory.",
        Kind::InvalidArgument => {
            "Expected a project directory. Check that the path points to a folder."
        }
        Kind::PermissionDenied => "Cannot access the project directory. Check its permissions.",
        Kind::Unavailable => "Project directory is temporarily unavailable. Try again.",
        _ => return error.into(),
    };
    anyhow::Error::new(error).context(kind.message(message))
}

/// Classify a read using only the repository-relative path in the public explanation.
#[must_use]
pub fn read_error(error: std::io::Error, path: &str) -> anyhow::Error {
    let kind = read_kind(error.kind());
    if kind == Kind::Internal {
        return error.into();
    }
    anyhow::Error::new(error).context(kind.message(format!("cannot read `{path}`")))
}

pub(super) fn read_kind(kind: ErrorKind) -> Kind {
    match kind {
        ErrorKind::NotFound => Kind::NotFound,
        ErrorKind::PermissionDenied => Kind::PermissionDenied,
        ErrorKind::InvalidData
        | ErrorKind::InvalidInput
        | ErrorKind::IsADirectory
        | ErrorKind::NotADirectory => Kind::InvalidArgument,
        ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted => Kind::Unavailable,
        _ => Kind::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use error::Error as Failure;
    use std::io::Error;

    #[test]
    fn directory_failures_keep_private_causes() {
        for (cause, kind) in [
            (ErrorKind::PermissionDenied, Kind::PermissionDenied),
            (ErrorKind::TimedOut, Kind::Unavailable),
            (ErrorKind::Other, Kind::Internal),
        ] {
            let error = directory_error(Error::new(cause, "private"));
            assert!(error.is::<Error>());
            let public = Failure::from(error);
            assert_eq!(public.kind, kind);
            assert!(!public.message.contains("private"));
        }
    }

    #[test]
    fn expose_only_relative_paths() {
        let error = read_error(Error::new(ErrorKind::PermissionDenied, "private"), "src/lib.rs");
        assert!(error.is::<Error>());
        let public = Failure::from(error);
        assert_eq!(public.kind, Kind::PermissionDenied);
        assert_eq!(public.message, "cannot read `src/lib.rs`");
    }
}
