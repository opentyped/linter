//! Versioned project files live in .stopslop. Its local directory can be discarded.
use crate::database::Database;
pub use crate::database::path::{DATABASE_FILES, LOCAL, inspect};
use anyhow::{Result, ensure};
use error::Error;
use std::{
    fs::{self, File},
    io::Write as _,
    path::{Path, PathBuf},
};

/// Project files relative to the repository.
pub const PROJECT: &str = ".stopslop";
/// Project configuration file name.
pub const SPEC: &str = "stopslop.spec";
/// Lock guarding project publication.
pub const APPLY_LOCK: &str = "apply.lock";
pub(crate) const UI: &str = "ui.json";

/// Paths under the private directory must never re-enter the code index.
#[must_use]
pub fn is_internal(path: &Path) -> bool {
    let mut parts = path.iter();
    Path::new(LOCAL)
        .iter()
        .all(|name| parts.next().is_some_and(|part| part.eq_ignore_ascii_case(name)))
}

/// Repository-specific index outside an uninitialized project.
#[must_use]
pub fn cached(root: &Path, cache: &Path) -> PathBuf {
    let key = hash::Sha256::of(root.as_os_str().as_encoded_bytes()).to_string();
    cache.join("indexes-v2").join(key)
}

/// Prepare an index directory.
///
/// # Errors
/// A path is linked, invalid or unwritable.
pub fn prepare(directory: &Path) -> Result<()> {
    inspect(directory)?;
    fs::create_dir_all(directory)?;
    Ok(())
}

/// Prepare local storage without ignoring any project knowledge.
///
/// # Errors
/// The directory or ignore file is linked, invalid or unwritable.
pub fn runtime(root: &Path) -> Result<PathBuf> {
    let directory = root.join(LOCAL);
    prepare(&directory)?;
    let ignore = root.join(PROJECT).join(source::Repository::IGNORE);
    let lock = File::open(&directory)?;
    lock.lock()?;
    if let Ok(file) = ignore.symlink_metadata() {
        ensure!(
            file.is_file(),
            Error::permission_denied("expected a regular .stopslop/.gitignore")
        );
    }
    let rules = match fs::read_to_string(&ignore) {
        Ok(content) => content,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    if !protects_runtime(&rules) {
        let mut draft = tempfile::NamedTempFile::new_in(&directory)?;
        draft.write_all(rules.as_bytes())?;
        if !rules.is_empty() && !rules.ends_with('\n') {
            writeln!(draft)?;
        }
        writeln!(draft, "/local/")?;
        draft.persist(ignore)?;
    }
    Ok(directory)
}

/// A later negation can expose runtime data. Later exclusions only hide more files.
#[must_use]
pub fn protects_runtime(rules: &str) -> bool {
    rules.lines().rev().find(|line| *line == "/local/" || line.starts_with('!')) == Some("/local/")
}

/// Initialize project storage, reusing an existing code index when available.
///
/// # Errors
/// Storage, ignore rules or the database cannot be prepared.
pub fn init(root: &Path, cache: Option<&Path>) -> Result<()> {
    let directory = runtime(root)?;
    let previous = cache.map(|base| cached(root, base));
    Database::open_in(&directory, previous.as_deref())?;
    Ok(())
}
