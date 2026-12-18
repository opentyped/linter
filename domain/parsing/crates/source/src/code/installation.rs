//! Code that was installed or built, not written here: reading it would take the time of all
//! of it, to say what is wrong with somebody else's.

use std::collections::BTreeSet;

use word::path::within;

use super::mark::Mark;
use crate::{Languages, Root};

/// A directory of code that was installed or built, not written here.
#[derive(Debug)]
pub struct Installation {
    /// Its path from the root.
    pub directory: String,
    /// How many of the given files are in it.
    pub count: usize,
}

impl Installation {
    /// Those that hold some of `paths`, under `root`, as `languages` mark them. One inside another
    /// is of it, and is not told again.
    #[must_use]
    pub fn find(root: &Root, paths: &[String], languages: &Languages) -> Vec<Self> {
        let marks = languages.into_iter().flat_map(|language| &language.definition.installed);
        let marks: Vec<Mark> = marks.map(|mark| Mark::parse(mark)).collect();
        let ends = |path: &'_ String| -> Vec<usize> {
            path.match_indices('/').map(|(at, _)| at).collect()
        };
        // Sorted, a directory comes before those inside it.
        let directories: BTreeSet<&str> =
            paths.iter().flat_map(|path| ends(path).into_iter().map(|end| &path[..end])).collect();
        let is = |directory: &&str| marks.iter().any(|mark| mark.marks(&root.directory, directory));
        let mut found: Vec<Self> = Vec::new();
        for directory in directories.into_iter().filter(is) {
            if !found.iter().any(|outer| outer.holds(directory)) {
                let count = paths.iter().filter(|path| within(directory, path)).count();
                found.push(Self { directory: directory.to_owned(), count });
            }
        }
        found
    }

    /// Whether the file at `path` is in it.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        within(&self.directory, path)
    }
}
