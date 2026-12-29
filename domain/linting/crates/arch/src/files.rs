//! Validate project file identities and serialize competing writers.
use anyhow::{Context as _, Result, ensure};
use error::Error;
use same_file::Handle;
use spec::Spec;
use std::{
    fs,
    io::{self, ErrorKind, Write as _},
    path::Path,
};

pub(crate) fn filesystem(error: io::Error) -> anyhow::Error {
    let failure = match error.kind() {
        ErrorKind::NotFound => Error::not_found("project path not found"),
        ErrorKind::PermissionDenied => Error::permission_denied("project path access denied"),
        ErrorKind::AlreadyExists => Error::already_exists("project file already exists"),
        ErrorKind::WouldBlock | ErrorKind::TimedOut => {
            Error::unavailable("project storage temporarily unavailable")
        }
        _ => return error.into(),
    };
    anyhow::Error::new(error).context(failure)
}

/// Read the exact current spec, including an absent baseline.
///
/// # Errors
/// Refuse symlinks, invalid text and unreadable files.
pub fn existing(root: &Path) -> Result<Option<String>> {
    text(root, Spec::FILE)
}

pub(super) fn check_spec(root: &Path, expected: Option<&str>) -> Result<()> {
    ensure!(
        existing(root)?.as_deref() == expected,
        Error::aborted("stopslop.spec changed during publication")
    );
    Ok(())
}

pub(crate) fn text(root: &Path, name: &str) -> Result<Option<String>> {
    bytes(root, name)?
        .map(String::from_utf8)
        .transpose()
        .with_context(|| Error::failed_precondition(format!("{name} must contain UTF-8 text")))
}

pub(crate) fn bytes(root: &Path, name: &str) -> Result<Option<Vec<u8>>> {
    ensure!(
        root.join(name).parent().is_some_and(|parent| !parent.is_symlink()),
        Error::permission_denied("refusing a symlinked project directory")
    );
    if !regular(root, name)? {
        return Ok(None);
    }
    let bytes = source::read_source(root, name)?.with_context(|| {
        Error::failed_precondition(format!("expected a regular file without links at {name}"))
    })?;
    Ok(Some(bytes))
}

pub(crate) fn approval_file(
    root: &Path,
    lock: impl FnOnce(&fs::File) -> Result<()>,
) -> Result<Handle> {
    let directory = root.join("stopslop");
    let path = directory.join(store::local::APPLY_LOCK);
    ensure!(
        !directory.is_symlink() && !path.is_symlink(),
        Error::permission_denied("refusing a symlinked approval lock")
    );
    let file = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(filesystem)?;
    let opened = file.metadata().map_err(filesystem)?;
    ensure!(
        opened.is_file() && single_link(&opened),
        Error::permission_denied("expected a regular approval lock without links")
    );
    let guard = Handle::from_file(file).map_err(filesystem)?;
    lock(guard.as_file())?;
    // The path can change while waiting for the previous writer.
    ensure!(
        !directory.is_symlink() && identity(&path, &guard).is_some(),
        Error::aborted("approval lock changed during acquisition")
    );
    Ok(guard)
}

pub(crate) fn metadata(root: &Path, name: &str) -> Result<Option<fs::Metadata>> {
    match root.join(name).symlink_metadata() {
        Ok(info) => {
            ensure!(
                !info.is_symlink(),
                Error::permission_denied(format!("refusing symlink {name}"))
            );
            Ok(Some(info))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(source::read_error(error, name)),
    }
}

pub(crate) fn regular(root: &Path, name: &str) -> Result<bool> {
    let Some(info) = metadata(root, name)? else { return Ok(false) };
    ensure!(
        info.is_file(),
        Error::failed_precondition(format!("expected a regular file at {name}"))
    );
    Ok(true)
}

/// A writable project file. Keep its handle open so the same path cannot be
/// replaced with a different file carrying the same bytes.
#[derive(Debug)]
pub(crate) struct Writable {
    handle: Handle,
    permissions: fs::Permissions,
}

impl Writable {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let file = fs::File::options().read(true).append(true).open(path).map_err(filesystem)?;
        let permissions = file.metadata()?.permissions();
        ensure!(!permissions.readonly(), Error::permission_denied("project file is read-only"));
        let opened = Self { handle: Handle::from_file(file)?, permissions };
        ensure!(opened.matches(path), Error::aborted("project file changed or has multiple links"));
        Ok(opened)
    }

    /// Before the mode is copied, only the opened file identifies our reservation.
    pub(crate) fn reserve(path: &Path, previous: Option<&Self>) -> Result<Self> {
        let file = fs::File::create_new(path).map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                return anyhow::Error::new(error).context(Error::already_exists(format!(
                    "temporary file already exists: {name}"
                )));
            }
            filesystem(error)
        })?;
        let handle = Handle::from_file(file).map_err(filesystem)?;
        let file = handle.as_file();
        let mode = match previous {
            Some(original) => file
                .set_permissions(original.permissions.clone())
                .map(|()| original.permissions.clone()),
            None => file.metadata().map(|info| info.permissions()),
        };
        let permissions = mode.map_err(|cause| {
            if identity(path, &handle).is_some() {
                drop(fs::remove_file(path));
            }
            filesystem(cause)
        })?;
        Ok(Self { handle, permissions })
    }

    pub(crate) fn write(&mut self, content: &[u8]) -> io::Result<()> {
        let file = self.handle.as_file_mut();
        file.write_all(content)?;
        file.sync_all()
    }

    pub(crate) fn append_lines(&mut self, lines: &[String]) -> io::Result<()> {
        let file = self.handle.as_file_mut();
        writeln!(file, "\n{}", lines.join("\n"))?;
        file.sync_all()
    }

    pub(crate) fn contains(&self, path: &Path, content: &[u8]) -> bool {
        self.matches(path)
            && self.handle.as_file().metadata().is_ok_and(|info| info.len() == content.len() as u64)
            && fs::read(path).is_ok_and(|body| body == content)
    }

    pub(crate) fn matches(&self, path: &Path) -> bool {
        identity(path, &self.handle).is_some_and(|info| info.permissions() == self.permissions)
    }
}

fn identity(path: &Path, opened: &Handle) -> Option<fs::Metadata> {
    let info = path.symlink_metadata().ok()?;
    (info.is_file()
        && single_link(&info)
        && Handle::from_path(path).is_ok_and(|file| file == *opened))
    .then_some(info)
}

pub(crate) fn single_link(info: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        info.nlink() == 1
    }
    #[cfg(not(unix))]
    {
        info.is_file()
    }
}
