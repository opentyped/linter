//! What a working tree lists under one of its directories.

use super::Entry;

/// What a working tree lists under one of its directories: its files, and the repositories inside
/// it, each once, sorted by their paths.
#[derive(Debug, Default)]
pub struct Entries {
    /// Those it tracks, ignored or not, and those it would add.
    pub all: Vec<Entry>,
    /// Those it would add.
    pub untracked: Vec<Entry>,
}

impl Entries {
    /// Has `entry` be one of them, and one it would add when it is `untracked`.
    pub(super) fn add(&mut self, entry: Entry, untracked: bool) {
        if untracked {
            self.untracked.push(entry.clone());
        }
        self.all.push(entry);
    }

    /// Sorts them, each once.
    pub(super) fn sort(&mut self) {
        for entries in [&mut self.all, &mut self.untracked] {
            entries.sort_by_cached_key(ToString::to_string);
            entries.dedup();
        }
    }
}
