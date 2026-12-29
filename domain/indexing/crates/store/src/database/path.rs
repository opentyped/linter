//! Paths `SQLite` may open for a single project database.
use anyhow::{Result, ensure};
use error::Error;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::{fs::Metadata, path::Path};

/// A pending move owns both the new database and its `SQLite` sidecars.
pub const UPGRADE: &str = "stopslop.db.upgrade";
pub(crate) const FILE: &str = "stopslop.db";
pub(crate) const DATABASE_FILES: [&str; 4] =
    [FILE, "stopslop.db-wal", "stopslop.db-shm", "stopslop.db-journal"];

/// Inspect the database and `SQLite` sidecars without opening them. Missing files are allowed.
///
/// # Errors
/// Reject symbolic links, unexpected file types and, on Unix, files with multiple hard links.
pub fn inspect(directory: &Path) -> Result<Option<Metadata>> {
    let Some(folder) = local_metadata(directory)? else { return Ok(None) };
    ensure!(folder.is_dir(), Error::failed_precondition("expected a database directory"));
    ensure!(
        local_metadata(&directory.join(UPGRADE))?.is_none(),
        Error::failed_precondition("project upgrade incomplete. Run `stopslop upgrade` to resume")
    );
    let mut database = None;
    for name in DATABASE_FILES {
        if let Some(file) = local_metadata(&directory.join(name))? {
            ensure!(
                file.is_file(),
                Error::failed_precondition(format!("expected a regular file for {name}"))
            );
            #[cfg(unix)]
            match file.nlink() {
                // SQLite can unlink a WAL or shared memory file during the metadata lookup.
                0 => continue,
                1 => (),
                _ => {
                    return Err(
                        Error::permission_denied(format!("refusing hard links to {name}")).into()
                    );
                }
            }
            if name == FILE {
                database = Some(file);
            }
        }
    }
    Ok(database)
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
