//! Code that was installed or built, not written here: reading it would take the time of all
//! of it, to say what is wrong with somebody else's.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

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
    /// Count file occurrences by installation, in directory path order.
    /// A directory already covered by an earlier installation gets no separate row.
    #[must_use]
    pub fn find(root: &Root, paths: &[String], languages: &Languages) -> Vec<Self> {
        let files = paths.iter().map(String::as_str);
        let folders = InstalledFolders::detect(&root.directory, files, languages.marks());
        let mut counts = BTreeMap::new();
        for path in paths {
            for directory in folders.containing(path) {
                *counts.entry(directory).or_default() += 1;
            }
        }
        counts
            .into_iter()
            .map(|(directory, count)| Self { directory: directory.to_owned(), count })
            .collect()
    }

    /// Whether the file at `path` is in it.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        RelativePath::new(path).starts_with(&self.directory)
    }
}

/// Match by path component, but keep the first spelling of each installed directory for reports.
#[derive(Default)]
pub(super) struct InstalledFolders<'a> {
    // Each (parent, name) gets one folder number. Zero is reserved for the root.
    children: BTreeMap<(usize, &'a str), usize>,
    directories: BTreeMap<usize, &'a str>,
}

impl<'a> InstalledFolders<'a> {
    const ROOT: usize = 0;

    pub(super) fn detect<'m>(
        root: &Path,
        files: impl Iterator<Item = &'a str>,
        marks: impl Iterator<Item = &'m String>,
    ) -> Self {
        let marks: Vec<_> = marks.map(|mark| Mark::parse(mark)).collect();
        let directories: BTreeSet<_> = files
            .flat_map(|path| path.match_indices('/').map(move |(end, _)| &path[..end]))
            .collect();
        let mut folders = Self::default();
        for directory in directories {
            if marks.iter().any(|mark| mark.marks(root, directory)) {
                folders.insert(directory);
            }
        }
        folders
    }

    fn insert(&mut self, directory: &'a str) {
        let mut folder = Self::ROOT;
        for part in RelativePath::new(directory) {
            if self.directories.contains_key(&folder) {
                return;
            }
            let next = self.children.len() + 1;
            folder = *self.children.entry((folder, part)).or_insert(next);
        }
        self.directories.entry(folder).or_insert(directory);
    }

    /// A different spelling can sort a child before its parent. Both count in the report.
    pub(super) fn containing<'p>(&'p self, path: &'p str) -> impl Iterator<Item = &'a str> + 'p {
        let mut folder = Self::ROOT;
        let parents = RelativePath::new(path).iter().map_while(move |part| {
            folder = *self.children.get(&(folder, part))?;
            Some(folder)
        });
        std::iter::once(Self::ROOT)
            .chain(parents)
            .filter_map(|id| self.directories.get(&id).copied())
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
