//! Runtime paths for isolated Git checkouts.
use anyhow::{Result, ensure};
use error::Error;
use std::path::{Path, PathBuf};
use store::local;

const WORKTREES: &str = "worktrees";

/// Identify a candidate owner and assignment without granting access.
pub(crate) fn assignment(root: &Path) -> Option<(&Path, &str)> {
    let id = root.file_name()?.to_str()?;
    let trees = root.parent()?;
    let runtime = trees.parent()?;
    if !trees.ends_with(WORKTREES) || !runtime.ends_with(local::LOCAL) || !assignment_id(id) {
        return None;
    }
    Some((runtime.parent()?.parent()?, id))
}

fn assignment_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn checkout(root: &Path, id: &str) -> Result<PathBuf> {
    ensure!(assignment_id(id), Error::invalid_argument("invalid assignment id"));
    let directory = root.join(local::LOCAL).join(WORKTREES);
    ensure!(!directory.is_symlink(), Error::permission_denied("linked worktree directory"));
    let path = directory.join(id);
    ensure!(!path.is_symlink(), Error::permission_denied("linked assignment"));
    Ok(path)
}

pub(crate) fn identifier(field: &str, id: &str, parts: usize) -> Result<()> {
    let valid = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    };
    ensure!(
        id.len() <= 120 && id.split('/').count() == parts && id.split('/').all(valid),
        Error::invalid_argument(format!(
            "invalid id: use {} (at most 120 bytes) with lowercase letters, digits, '-' or '_'",
            if parts == 1 { "name" } else { "group/name" }
        ))
        .field(field, "invalid identifier")
    );
    Ok(())
}
