//! Project storage paths, initialization and files excluded from indexing.
use crate::Store;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub(crate) const DATABASE_FILES: [&str; 4] =
    [Store::FILE, "arch.db-wal", "arch.db-shm", "arch.db-journal"];

/// Local workflow lock beside the database.
pub const APPLY_LOCK: &str = "arch.db.apply";

const DRAFT: &str = "arch.db.proposal.";

/// File name for a spec awaiting atomic replacement.
#[must_use]
pub fn proposal(run: i64) -> String {
    format!("{DRAFT}{run}.tmp")
}

/// Whether a repository-relative file is owned by the linter.
#[must_use]
pub fn is_internal(path: &Path) -> bool {
    let Some(directory) = path.parent().and_then(Path::to_str) else { return false };
    if !directory.eq_ignore_ascii_case("arch") {
        return false;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else { return false };
    let name = name.to_ascii_lowercase();
    DATABASE_FILES.contains(&name.as_str()) || name == APPLY_LOCK || is_draft(&name)
}

fn is_draft(name: &str) -> bool {
    name.strip_prefix(DRAFT)
        .and_then(|tail| tail.strip_suffix(".tmp"))
        .and_then(|id| id.parse::<i64>().ok())
        .is_some_and(|id| id > 0 && name == proposal(id))
}

/// Repository-specific index directory under the download cache.
#[must_use]
pub fn cached(root: &Path, cache: &Path) -> PathBuf {
    let key = hash::Sha256::of(root.as_os_str().as_encoded_bytes()).to_string();
    cache.join("indexes").join(key)
}

/// Prepare the database directory without replacing a project's existing ignore rules.
///
/// # Errors
/// On a symlinked database or inaccessible directory.
pub fn prepare(directory: &Path) -> Result<()> {
    anyhow::ensure!(
        !directory.is_symlink() && !directory.join(Store::FILE).is_symlink(),
        "expected local database at {}",
        directory.display()
    );
    std::fs::create_dir_all(directory)?;
    ignore_database(directory)
}

/// Create local storage and ignore the entire architecture directory.
///
/// # Errors
/// If project storage or ignore rules cannot be prepared.
pub fn init(root: &Path, cache: Option<&Path>) -> Result<()> {
    let directory = root.join("arch");
    let path = directory.join(Store::FILE);
    anyhow::ensure!(
        !directory.is_symlink() && !path.is_symlink(),
        "expected local project storage"
    );
    std::fs::create_dir_all(&directory)?;
    anyhow::ensure!(!path.try_exists()? || path.is_file(), "expected a database file");
    ignore(root)?;
    if !path.try_exists()? {
        let previous = cache.map(|base| cached(root, base));
        Store::open_in(&directory, previous.as_deref())?;
    }
    Ok(())
}

fn ignore_database(directory: &Path) -> Result<()> {
    let ignore = directory.join(".gitignore");
    match std::fs::File::create_new(ignore) {
        Ok(mut file) => {
            use std::io::Write as _;
            writeln!(file, "/.gitignore\n/{}*", Store::FILE)?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn ignore(root: &Path) -> Result<()> {
    use std::{
        fs,
        io::{ErrorKind, Write as _},
    };
    let path = root.join(".gitignore");
    anyhow::ensure!(!path.is_symlink(), "refusing symlinked .gitignore");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    if bytes
        .split(|b| *b == b'\n')
        .any(|line| matches!(line.strip_suffix(b"\r").unwrap_or(line), b"/arch/" | b"arch/"))
    {
        return Ok(());
    }
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        writeln!(file)?;
    }
    writeln!(file, "/arch/")?;
    Ok(())
}
