//! Project storage paths, initialization and files excluded from indexing.
use crate::Store;
use crate::database::path::DATABASE_FILES;
pub use crate::database::path::{UPGRADE, inspect};
use anyhow::{Result, ensure};
use error::Error;
use std::path::{Path, PathBuf};

/// Project configuration file name inside the storage directory.
pub const SPEC: &str = "stopslop.spec";
/// Pre-Stopslop project paths, used only for upgrade detection.
pub const LEGACY_SPEC: &str = "arch/arch.spec";
/// Database from before the storage rename.
pub const LEGACY_DATABASE: &str = "arch/arch.db";
/// Git ignore rules beside project storage.
pub const IGNORE: &str = source::Repository::IGNORE;

/// Local workflow lock beside the database.
pub const APPLY_LOCK: &str = "stopslop.db.apply";

pub(crate) const UI: &str = "ui.json";
const DRAFT: &str = "stopslop.db.proposal.";

/// File name for a spec awaiting atomic replacement.
#[must_use]
pub fn proposal(run: i64) -> String {
    format!("{DRAFT}{run}.tmp")
}

/// Exact runtime names beside the project database. Numbered proposals use a separate pattern.
pub fn runtime_files() -> impl Iterator<Item = &'static str> {
    DATABASE_FILES.into_iter().chain([
        APPLY_LOCK,
        UPGRADE,
        "stopslop.db.upgrade.tmp",
        UI,
        "stopslop.spec.tmp",
        "stopslop.lock.tmp",
    ])
}

/// Whether a repository-relative file is owned by Stopslop.
#[must_use]
pub fn is_internal(path: &Path) -> bool {
    let Some(name) = project_name(path) else { return false };
    let name = name.to_ascii_lowercase();
    runtime_files().any(|file| file == name) || is_draft(&name)
}

/// Project UI state can exist before the index moves out of the cache.
#[must_use]
pub fn is_ui(path: &Path) -> bool {
    project_name(path).is_some_and(|name| name.eq_ignore_ascii_case(UI))
}

fn project_name(path: &Path) -> Option<&str> {
    if !path.parent()?.to_str()?.eq_ignore_ascii_case("stopslop") {
        return None;
    }
    path.file_name()?.to_str()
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
    inspect(directory)?;
    std::fs::create_dir_all(directory)?;
    ignore_database(directory)
}

/// Create local storage and ignore the entire architecture directory.
///
/// # Errors
/// If project storage or ignore rules cannot be prepared.
pub fn init(root: &Path, cache: Option<&Path>) -> Result<()> {
    let directory = root.join("stopslop");
    let exists = inspect(&directory)?.is_some();
    ensure!(
        exists
            || (!root.join(LEGACY_DATABASE).try_exists()?
                && !root.join(LEGACY_SPEC).try_exists()?
                && !root.join("arch.spec").try_exists()?),
        Error::failed_precondition(
            "Run `stopslop upgrade` before initializing an existing project."
        )
    );
    let previous = cache.map(|base| cached(root, base));
    if exists {
        check_existing(&directory.join(Store::FILE))?;
    } else if let Some(source) = &previous
        && inspect(source)?.is_some()
    {
        check_existing(&source.join(Store::FILE))?;
    }
    ignore(root)?;
    if !exists {
        std::fs::create_dir_all(&directory)?;
        Store::open_in(&directory, previous.as_deref())?;
    }
    Ok(())
}

/// Check existing storage without creating tables or changing its journal.
fn check_existing(path: &Path) -> Result<()> {
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(crate::database_error)?;
    crate::check_database(&db)
}

/// Create missing Git rules for runtime files in an existing storage directory.
/// Upgrades call this after verifying their pending database move.
///
/// # Errors
/// If the rules file cannot be created or written.
pub fn ignore_database(directory: &Path) -> Result<()> {
    let ignore = directory.join(IGNORE);
    match std::fs::File::create_new(ignore) {
        Ok(mut file) => {
            use std::io::Write as _;
            writeln!(file, "/{IGNORE}")?;
            for name in runtime_files() {
                writeln!(file, "/{name}")?;
            }
            // A negated glob for non-numeric names would undo a parent's ignore rules.
            for trailing in 0..=i64::MAX.ilog10() {
                let digits = "[0-9]".repeat(trailing as usize);
                writeln!(file, "/{DRAFT}[1-9]{digits}.tmp")?;
            }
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
    let path = root.join(IGNORE);
    if let Ok(metadata) = path.symlink_metadata() {
        ensure!(!metadata.is_symlink(), Error::permission_denied("refusing symlinked .gitignore"));
        ensure!(
            metadata.is_file(),
            Error::failed_precondition("expected a regular .gitignore file")
        );
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    let directory = root.join("stopslop");
    if already_ignored(root, &bytes)? {
        return Ok(());
    }
    ensure!(
        dedicated(&directory)?,
        Error::failed_precondition(
            "Ignoring stopslop/ would hide unrelated files. Move them or explicitly ignore /stopslop/ before running stopslop init."
        )
    );
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        writeln!(file)?;
    }
    writeln!(file, "/stopslop/")?;
    Ok(())
}

fn already_ignored(root: &Path, rules: &[u8]) -> Result<bool> {
    let mut lines = rules
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.is_empty() && !line.starts_with(b"#"));
    let directory_rule = |line: &[u8]| matches!(line, b"/stopslop/" | b"stopslop/");
    if lines.clone().next_back().is_some_and(directory_rule) {
        return Ok(true);
    }
    // A private Git exclude must not substitute for a rule in the project.
    if lines.any(directory_rule)
        && let Ok(repository) = source::Repository::open(root)
    {
        return repository.ignores(&root.join("stopslop"));
    }
    Ok(false)
}

fn dedicated(directory: &Path) -> Result<bool> {
    if !directory.try_exists()? {
        return Ok(true);
    }
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let configuration =
            matches!(name.to_str(), Some(SPEC | "stopslop.lock" | "stopslop.accepted" | IGNORE));
        if !entry.file_type()?.is_file()
            || (!configuration && !is_internal(&Path::new("stopslop").join(name)))
        {
            return Ok(false);
        }
    }
    Ok(true)
}
