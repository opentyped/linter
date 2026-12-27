use std::path::{Path, PathBuf};

use anyhow::Result;
use download::Cache;
use store::Store;

/// The directory of a repository that keeps what it is held to, and its index beside that.
const ARCH: &str = "arch";

/// Where the index of a repository is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Storage {
    /// In the repository's `arch/`, beside what else is kept of it.
    Arch(PathBuf),
    /// In the cache, where the repository has no place for it: nothing is written where nobody asked for it.
    Cache(PathBuf),
}

impl Storage {
    /// Where the index of the repository at `root` is kept: in its `arch/` where that is a place for it, and else
    /// in `cache`.
    pub(crate) fn of(root: &Path, cache: &Cache) -> Self {
        if Self::has_arch(root) { Self::arch(root) } else { Self::cache(root, cache) }
    }

    /// The one in the `arch/` of the repository at `root`.
    pub(crate) fn arch(root: &Path) -> Self {
        Self::Arch(root.join(ARCH))
    }

    /// The one in `cache` for the repository at `root`, by its path.
    pub(crate) fn cache(root: &Path, cache: &Cache) -> Self {
        Self::Cache(store::local::cached(root, cache.directory()))
    }

    /// Whether `directory` has an `arch/` of its own, and with it a place for an index: one that holds what the
    /// repository is held to, or an index. A directory `arch/` of other things is none.
    pub(crate) fn has_arch(directory: &Path) -> bool {
        let arch = directory.join(ARCH);
        arch.join("arch.spec").is_file() || arch.join(Store::FILE).symlink_metadata().is_ok()
    }

    /// The directory it is in.
    pub(crate) fn directory(&self) -> &Path {
        let (Self::Arch(directory) | Self::Cache(directory)) = self;
        directory
    }

    /// Whether the file at `path`, from the root of the repository, is the index or one kept beside it: it is no
    /// file of the code, also where Git was not told so. None is, of one kept in the cache.
    pub(crate) fn holds(&self, path: &Path) -> bool {
        matches!(self, Self::Arch(_)) && store::local::is_internal(path)
    }

    /// Makes the directory, where it is not there, and a `.gitignore` that hides the index and what is kept beside
    /// it from Git, unless there is one: it is made of the code, and made again.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub(crate) fn prepare(&self) -> Result<()> {
        store::local::prepare(self.directory())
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
        store::local::inspect(storage.directory())?.as_ref().map(Self::of).transpose()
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
