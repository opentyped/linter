mod code;
mod path;

use anyhow::Result;

pub(crate) use code::Code;
pub(crate) use path::Path;

/// The files of a repository.
pub(crate) struct Repository {
    root: std::path::PathBuf,
}

impl Repository {
    /// The one `directory` is in.
    ///
    /// # Errors
    ///
    /// When it is in none.
    pub(crate) fn of(directory: &std::path::Path) -> Result<Self> {
        Ok(Self { root: source::Repository::open(directory)?.top().to_owned() })
    }

    /// Where it is.
    pub(crate) fn root(&self) -> &std::path::Path {
        &self.root
    }

    /// Whether something is at `path`.
    pub(crate) fn has(&self, path: &Path) -> bool {
        self.root.join(path).exists()
    }
}
