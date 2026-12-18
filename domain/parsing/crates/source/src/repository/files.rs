//! The files of a working tree under one of its directories.

use std::path::Path;

use super::Entry;

/// The files of a working tree under one of its directories, each once, sorted by their paths.
#[derive(Debug, Default)]
pub struct Files {
    /// Those it tracks, ignored or not, and those it would add.
    pub all: Vec<Entry>,
    /// Those it would add.
    pub untracked: Vec<Entry>,
}

impl Files {
    /// Has `entry` be one of them, and one it would add when it is `untracked`.
    pub(super) fn add(&mut self, entry: Entry, untracked: bool) {
        if untracked {
            self.untracked.push(entry.clone());
        }
        self.all.push(entry);
    }

    /// Sorts them, each once.
    pub(super) fn sort(&mut self) {
        for paths in [&mut self.all, &mut self.untracked] {
            paths.sort_by_cached_key(ToString::to_string);
            paths.dedup();
        }
    }

    /// What Git calls `path`, by its path from `directory`, when it is there and `below` the top as
    /// `directory` is. A name that is not UTF-8 is in no spec.
    pub(super) fn entry(directory: &Path, below: &Path, path: &[u8]) -> Option<Entry> {
        let path = Path::new(str::from_utf8(path).ok()?).strip_prefix(below).ok()?;
        let path = path.to_str()?.trim_end_matches('/');
        // What is tracked may be gone. Git lists all file by file, but for a repository inside this one.
        let is_inner = directory.join(path).symlink_metadata().ok()?.is_dir();
        let path = path.to_owned();
        Some(if is_inner { Entry::Repository(path) } else { Entry::File(path) })
    }
}
