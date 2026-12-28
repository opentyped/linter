//! Code that was installed or built, not written here: reading it would take the time of all
//! of it, to say what is wrong with somebody else's.

use std::{collections::BTreeSet, path::Path};

use relative_path::RelativePath;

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
        Self::from_marks(&root.directory, paths, languages.marks())
    }

    pub(super) fn from_marks<'a>(
        root: &Path,
        paths: &[String],
        marks: impl Iterator<Item = &'a String>,
    ) -> Vec<Self> {
        let marks: Vec<Mark> = marks.map(|mark| Mark::parse(mark)).collect();
        let ends = |path: &'_ String| -> Vec<usize> {
            path.match_indices('/').map(|(at, _)| at).collect()
        };
        // Sorted, a directory comes before those inside it.
        let directories: BTreeSet<&str> =
            paths.iter().flat_map(|path| ends(path).into_iter().map(|end| &path[..end])).collect();
        let is = |directory: &&str| marks.iter().any(|mark| mark.marks(root, directory));
        let mut found: Vec<Self> = Vec::new();
        for directory in directories.into_iter().filter(is) {
            if !found.iter().any(|outer| outer.holds(directory)) {
                let count = paths
                    .iter()
                    .filter(|path| RelativePath::new(path).starts_with(directory))
                    .count();
                found.push(Self { directory: directory.to_owned(), count });
            }
        }
        found
    }

    /// Whether the file at `path` is in it.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        RelativePath::new(path).starts_with(&self.directory)
    }
}

/// What marks a directory as installed, as a language writes it: `deps` is one of that name,
/// `deps/list.txt` one of that name with that file in it, `*/deps.txt` any with that file.
enum Mark<'a> {
    /// A directory of that name.
    Name(&'a str),
    /// A directory with a file in it.
    File {
        /// The name of the directory; none for any.
        name: Option<&'a str>,
        /// The file.
        file: &'a str,
    },
}

impl<'a> Mark<'a> {
    /// The one `text` writes.
    fn parse(text: &'a str) -> Self {
        match text.split_once('/') {
            None => Self::Name(text),
            Some((name, file)) => Self::File { name: Some(name).filter(|name| *name != "*"), file },
        }
    }

    /// Whether it marks `directory`, from `root`. The file is looked for on disk: Git may ignore
    /// it.
    fn marks(&self, root: &Path, directory: &str) -> bool {
        let named = |name: &str| RelativePath::new(directory).file_name() == Some(name);
        match *self {
            Self::Name(name) => named(name),
            Self::File { name, file } => {
                name.is_none_or(named) && root.join(directory).join(file).is_file()
            }
        }
    }
}
