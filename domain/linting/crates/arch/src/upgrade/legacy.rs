//! Supported project layouts and the exact names each original file can have.
use std::{fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use error::Error;
use same_file::Handle;
use spec::{Lock, Spec, Stored as _};
use store::local::{LEGACY_DATABASE as OLD_DATABASE, LEGACY_SPEC};

use super::recovery::Inventory;
use crate::{
    DATABASE,
    files::{metadata, regular},
};

/// The original repository-root spec.
pub(crate) const OLD_SPEC: &str = "arch.spec";

pub(super) const CONFIG: [(&str, &str, &str); 2] =
    [(OLD_SPEC, LEGACY_SPEC, Spec::FILE), ("arch.lock", "arch/arch.lock", Lock::FILE)];
pub(super) const DATABASE_SUFFIXES: [&str; 4] = ["-wal", "-shm", "-journal", ""];

/// Select only known project paths. A missing original still participates if its
/// identity was recorded before the first move.
pub(super) struct LegacyFiles<'a> {
    root: &'a Path,
    record: Option<&'a Inventory>,
    moves: Vec<LegacyFile>,
}

impl<'a> LegacyFiles<'a> {
    pub(super) fn scan(
        root: &'a Path,
        allow_root: bool,
        record: Option<&'a Inventory>,
    ) -> Result<Vec<LegacyFile>> {
        metadata(root, "stopslop")?;
        let arch = metadata(root, "arch")?.is_none_or(|info| info.is_dir());
        let mut files = Self { root, record, moves: Vec::new() };
        let database = arch && files.present(OLD_DATABASE)?;
        let nested = database || (arch && files.present(LEGACY_SPEC)?);
        let original = allow_root && files.present(OLD_SPEC)?;
        for (name, inside, to) in CONFIG {
            files.select(to, &[original.then_some(name), nested.then_some(inside)])?;
        }
        files.database(database)?;
        ensure!(!files.moves.is_empty(), Error::failed_precondition("empty upgrade record"));
        Ok(files.moves)
    }

    fn present(&self, name: &str) -> Result<bool> {
        Ok(regular(self.root, name)? || self.record.is_some_and(|prior| prior.includes(name)))
    }

    // Reserve all sidecars, even those without a corresponding source.
    fn database(&mut self, exists: bool) -> Result<()> {
        for suffix in DATABASE_SUFFIXES {
            let from = format!("{OLD_DATABASE}{suffix}");
            self.select(&format!("{DATABASE}{suffix}"), &[exists.then_some(&from)])?;
        }
        Ok(())
    }

    fn original<'s>(&self, to: &str, candidates: &[Option<&'s str>]) -> Result<Option<&'s str>> {
        let mut source = None;
        for &name in candidates.iter().flatten() {
            if self.present(name)? {
                ensure!(
                    source.is_none(),
                    Error::failed_precondition(format!("multiple legacy files for {to}"))
                );
                source = Some(name);
            }
        }
        Ok(source)
    }

    fn select(&mut self, to: &str, candidates: &[Option<&str>]) -> Result<()> {
        if let Some(from) = self.original(to, candidates)? {
            self.moves.push(LegacyFile::open(self.root, from, to)?);
        } else {
            ensure!(
                metadata(self.root, to)?.is_none(),
                Error::failed_precondition(format!("already exists: {to}"))
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Location {
    Original,
    Paired,
    Moved,
}
use Location::{Moved, Original, Paired};

impl Location {
    fn check_links(self, handle: &Handle, to: &str) -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            let count = if self == Paired { 2 } else { 1 };
            ensure!(
                handle.as_file().metadata()?.nlink() == count,
                Error::failed_precondition(format!("unexpected hard links for {to}"))
            );
        }
        #[cfg(not(unix))]
        ensure!(
            handle.as_file().metadata()?.is_file(),
            Error::failed_precondition("expected a regular file")
        );
        Ok(())
    }
}

#[derive(PartialEq)]
pub(super) struct LegacyFile {
    pub(super) from: String,
    to: String,
    pub(super) handle: Handle,
    location: Location,
}

impl LegacyFile {
    fn open(root: &Path, from: &str, to: &str) -> Result<Self> {
        let open = |name: &str| -> Result<_> {
            Ok(regular(root, name)?.then(|| Handle::from_path(root.join(name))).transpose()?)
        };
        let (handle, location) = match (open(from)?, open(to)?) {
            (Some(source), None) => (source, Original),
            (None, Some(target)) => (target, Moved),
            (Some(source), Some(target)) if source == target => (source, Paired),
            (Some(_), Some(_)) => {
                return Err(Error::failed_precondition(format!("already exists: {to}")).into());
            }
            _ => {
                return Err(
                    Error::failed_precondition(format!("missing upgrade file: {to}")).into()
                );
            }
        };
        location.check_links(&handle, to)?;
        Ok(Self { from: from.into(), to: to.into(), handle, location })
    }

    fn verify(&self, root: &Path, expected: Location) -> Result<()> {
        let current = Self::open(root, &self.from, &self.to)?;
        ensure!(
            current.handle == self.handle && current.location == expected,
            Error::aborted(format!("upgrade file changed: {}", self.to))
        );
        Ok(())
    }

    fn link(&mut self, root: &Path) -> Result<()> {
        self.verify(root, Original)?;
        fs::hard_link(root.join(&self.from), root.join(&self.to))
            .with_context(|| format!("cannot move {} to {}", self.from, self.to))?;
        self.location = Paired;
        Ok(())
    }

    pub(super) fn retire(&mut self, root: &Path) -> Result<()> {
        if self.location == Paired {
            self.verify(root, Paired)?;
            fs::remove_file(root.join(&self.from))?;
            self.location = Moved;
        }
        self.verify(root, Moved)
    }
}

// Undo only links made by this invocation. An earlier attempt may already own pairs.
pub(super) fn link_destinations(root: &Path, files: &mut [LegacyFile]) -> Result<()> {
    let mut created = Vec::new();
    for file in files.iter_mut().filter(|file| file.location == Original) {
        if let Err(cause) = file.link(root) {
            rollback(root, created)?;
            return Err(cause);
        }
        created.push(&*file);
    }
    Ok(())
}

fn rollback(root: &Path, created: Vec<&LegacyFile>) -> Result<()> {
    for file in created.into_iter().rev() {
        file.verify(root, Paired)?;
        fs::remove_file(root.join(&file.to))?;
    }
    Ok(())
}
