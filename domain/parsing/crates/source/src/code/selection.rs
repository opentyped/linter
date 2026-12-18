//! Which of the files of the code are read.

use crate::Entry;

/// The paths of the code, split into the files that are read and what is left out, each in the
/// order given.
#[derive(Debug, Default)]
pub struct Selection {
    /// The files that are read.
    pub read: Vec<String>,
    /// What is left out.
    pub left_out: Vec<Entry>,
}

impl Selection {
    /// `entries`, with those `left_out` holds left out, and every repository inside: none of its
    /// files is of the code.
    pub fn split(entries: Vec<Entry>, left_out: impl Fn(&Entry) -> bool) -> Self {
        let mut selection = Self::default();
        for entry in entries {
            let left = left_out(&entry);
            match entry {
                Entry::File(path) if !left => selection.read.push(path),
                entry => selection.left_out.push(entry),
            }
        }
        selection
    }
}
