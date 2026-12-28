//! Paths `SQLite` may open for a single project database.
use anyhow::{Result, ensure};
use error::Error;
use std::{fs::Metadata, path::Path};

pub(crate) const FILE: &str = "stopslop.db";
pub(crate) const DATABASE_FILES: [&str; 4] =
    [FILE, "stopslop.db-wal", "stopslop.db-shm", "stopslop.db-journal"];

/// Inspect the database and `SQLite` sidecars without opening them. Missing files are allowed.
///
/// # Errors
/// Reject symbolic links and paths with the wrong file type.
pub fn inspect(directory: &Path) -> Result<Option<Metadata>> {
    let Some(folder) = local_metadata(directory)? else { return Ok(None) };
    ensure!(folder.is_dir(), Error::failed_precondition("expected a database directory"));
    let mut database = None;
    for name in DATABASE_FILES {
        if let Some(file) = local_metadata(&directory.join(name))? {
            ensure!(
                file.is_file(),
                Error::failed_precondition(format!("expected a regular file for {name}"))
            );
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
