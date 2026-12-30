use std::path::{Path, PathBuf};

use anyhow::Result;
use download::Cache;
use source::{Entry, Repository};
use store::local;

/// Where the index of a repository is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Storage {
    /// In the repository's `.stopslop/local/`, beside what else is kept of it.
    Arch(PathBuf),
    /// In the cache, where the repository has no place for it: nothing is written where nobody asked for it.
    Cache(PathBuf),
}

impl Storage {
    /// Where the index of the repository at `root` is kept: in its `.stopslop/local/` where that is a place for it, and else
    /// in `cache`.
    pub(crate) fn of(root: &Path, cache: &Cache) -> Self {
        if Self::has_arch(root) { Self::arch(root) } else { Self::cache(root, cache) }
    }

    /// The one in the `.stopslop/local/` of the repository at `root`.
    pub(crate) fn arch(root: &Path) -> Self {
        Self::Arch(root.join(local::LOCAL))
    }

    /// The one in `cache` for the repository at `root`, by its path.
    pub(crate) fn cache(root: &Path, cache: &Cache) -> Self {
        Self::Cache(local::cached(root, cache.directory()))
    }

    /// Clones may have project definitions before the first local database is opened.
    pub(crate) fn has_arch(directory: &Path) -> bool {
        directory.join(local::PROJECT).is_dir()
    }

    /// The directory it is in.
    pub(crate) fn directory(&self) -> &Path {
        let (Self::Arch(directory) | Self::Cache(directory)) = self;
        directory
    }

    /// Enumerate the working tree without Stopslop's own runtime files.
    pub(crate) fn entries(&self, root: &Path) -> Result<Vec<Entry>> {
        let mut entries = Repository::open(root)?.entries(root)?.all;
        entries.retain(|entry| entry.file().is_none_or(|path| !self.holds(Path::new(path))));
        Ok(entries)
    }

    /// Exclude the whole private subtree including nested agent worktrees.
    pub(crate) fn holds(&self, path: &Path) -> bool {
        matches!(self, Self::Arch(_)) && local::is_internal(path)
    }

    /// Protect project runtime files before opening the database.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub(crate) fn prepare(&self, root: &Path) -> Result<()> {
        match self {
            Self::Arch(_) => local::runtime(root).map(drop),
            Self::Cache(directory) => local::prepare(directory),
        }
    }
}

/// The file behind an open connection. `SQLite` writes change timestamps and size in place.
#[derive(PartialEq, Eq)]
pub(crate) struct Identity {
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(not(unix))]
    created: std::time::SystemTime,
}

impl Identity {
    pub(crate) fn read(storage: &Storage) -> Result<Option<Self>> {
        local::inspect(storage.directory())?.as_ref().map(Self::of).transpose()
    }

    #[cfg(unix)]
    fn of(metadata: &std::fs::Metadata) -> Result<Self> {
        use std::os::unix::fs::MetadataExt as _;
        Ok(Self { device: metadata.dev(), inode: metadata.ino() })
    }

    #[cfg(not(unix))]
    fn of(metadata: &std::fs::Metadata) -> Result<Self> {
        Ok(Self { created: metadata.created()? })
    }
}
