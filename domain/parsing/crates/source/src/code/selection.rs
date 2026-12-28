//! Which of the files of the code are read.

use std::path::Path;

use super::Installation;
use crate::{Entry, Languages, Root};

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

    /// The files of `entries` that were written here: code installed under `root`, as
    /// `languages` mark it, is left out, and a repository inside is dropped, as none of its files
    /// is of the code.
    #[must_use]
    pub fn written(entries: &[Entry], root: &Root, languages: &Languages) -> Self {
        Self::from_marks(entries, &root.directory, languages.marks())
    }

    pub(crate) fn from_marks<'a>(
        entries: &[Entry],
        root: &Path,
        marks: impl Iterator<Item = &'a String>,
    ) -> Self {
        let files: Vec<String> =
            entries.iter().filter_map(Entry::file).map(str::to_owned).collect();
        let installed = Installation::from_marks(root, &files, marks);
        let (left_out, read): (Vec<String>, _) =
            files.into_iter().partition(|path| installed.iter().any(|one| one.holds(path)));
        Self { read, left_out: left_out.into_iter().map(Entry::File).collect() }
    }
}
