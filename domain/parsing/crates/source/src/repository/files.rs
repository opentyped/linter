//! The files of a working tree under one of its directories.

use std::path::Path;

/// The files of a working tree under one of its directories, each once, sorted.
#[derive(Debug, Default)]
pub struct Files {
    /// Those it tracks, ignored or not, and those it would add. One that ends in `/` is a
    /// repository of its own.
    pub all: Vec<String>,
    /// Those it would add.
    pub untracked: Vec<String>,
}

impl Files {
    /// Has the file at `path` be one of them, and one it would add when it is `untracked`.
    pub(super) fn add(&mut self, path: String, untracked: bool) {
        if untracked {
            self.untracked.push(path.clone());
        }
        self.all.push(path);
    }

    /// Sorts them, each once.
    pub(super) fn sort(&mut self) {
        for paths in [&mut self.all, &mut self.untracked] {
            paths.sort_unstable();
            paths.dedup();
        }
    }

    /// The path from `directory` of what Git calls `path`, when it is there and `below` the top as
    /// `directory` is. A name that is not UTF-8 is in no spec.
    pub(super) fn path(directory: &Path, below: &Path, path: &[u8]) -> Option<String> {
        let path = Path::new(str::from_utf8(path).ok()?).strip_prefix(below).ok()?;
        let path = path.to_str()?.trim_end_matches('/');
        // What is tracked may be gone. Git lists all file by file, but for a repository inside this one.
        let is_inner = directory.join(path).symlink_metadata().ok()?.is_dir();
        Some(if is_inner { format!("{path}/") } else { path.to_owned() })
    }
}
