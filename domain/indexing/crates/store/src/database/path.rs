//! Paths `SQLite` may open for a single project database.
use anyhow::{Result, ensure};
use error::Error;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::{fs::Metadata, path::Path};

/// Runtime data relative to the repository.
pub const LOCAL: &str = ".stopslop/local";
pub(crate) const FILE: &str = "stopslop.db";
/// Cache and sidecars that may be discarded after closing all connections.
pub const DATABASE_FILES: [&str; 4] =
    [FILE, "stopslop.db-wal", "stopslop.db-shm", "stopslop.db-journal"];

/// Inspect the database and `SQLite` sidecars without opening them. Missing files are allowed.
///
/// # Errors
/// Reject symbolic links, unexpected file types and, on Unix, files with multiple hard links.
pub fn inspect(directory: &Path) -> Result<Option<Metadata>> {
    if directory.ends_with(LOCAL)
        && let Some(parent) = directory.parent()
    {
        local_metadata(parent)?;
    }
    let Some(folder) = local_metadata(directory)? else { return Ok(None) };
    ensure!(folder.is_dir(), Error::failed_precondition("expected a database directory"));
    let [database, sidecars @ ..] = DATABASE_FILES;
    for name in sidecars {
        inspect_file(directory, name)?;
    }
    inspect_file(directory, database)
}

fn inspect_file(directory: &Path, name: &str) -> Result<Option<Metadata>> {
    let Some(file) = local_metadata(&directory.join(name))? else { return Ok(None) };
    ensure!(
        file.is_file(),
        Error::failed_precondition(format!("expected a regular file for {name}"))
    );
    #[cfg(unix)]
    match file.nlink() {
        // SQLite can unlink a WAL or shared memory file during the metadata lookup.
        0 => return Ok(None),
        1 => (),
        _ => return Err(Error::permission_denied(format!("refusing hard links to {name}")).into()),
    }
    Ok(Some(file))
}

fn local_metadata(path: &Path) -> Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(metadata) => {
            ensure!(
                !metadata.is_symlink(),
                Error::permission_denied("refusing a symlink in project database storage")
            );
            Ok(Some(metadata))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(source::read_error(e, "project database")),
    }
}
