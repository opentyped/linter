//! Which of the files of the code are read.

use std::path::Path;

use super::installation::InstalledFolders;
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

    /// Keep project files in `read` and installed files in `left_out`, in input order.
    /// Unlike `split`, this skips nested repositories entirely.
    #[must_use]
    pub fn written(entries: &[Entry], root: &Root, languages: &Languages) -> Self {
        Self::excluding_installations(entries, &root.directory, languages.marks())
    }

    pub(crate) fn excluding_installations<'a>(
        entries: &[Entry],
        root: &Path,
        marks: impl Iterator<Item = &'a String>,
    ) -> Self {
        let files = entries.iter().filter_map(Entry::file);
        let installed = InstalledFolders::detect(root, files.clone(), marks);
        let mut selection = Self::default();
        for path in files {
            if installed.containing(path).next().is_some() {
                selection.left_out.push(Entry::File(path.to_owned()));
            } else {
                selection.read.push(path.to_owned());
            }
        }
        selection
    }
}
