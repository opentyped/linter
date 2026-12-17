//! Code that was installed or built, not written here: reading it would take the time of all
//! of it, to say what is wrong with somebody else's.

use std::{collections::BTreeSet, path::Path, sync::Arc};

use lang::Language;
use word::path::within;

/// A directory of it.
#[derive(Debug)]
pub struct Installed {
    /// Its path from the root.
    pub directory: String,
    /// How many files are in it.
    pub count: usize,
}

impl Installed {
    /// Those among `paths`, under `root`, as `languages` mark them. One inside another goes with it.
    #[must_use]
    pub fn among(root: &Path, paths: &[String], languages: &[Arc<Language>]) -> Vec<Self> {
        let marks = languages.iter().flat_map(|language| &language.definition.installed);
        let marks: BTreeSet<&str> = marks.map(String::as_str).collect();
        let ends = |path: &'_ String| -> Vec<usize> {
            path.match_indices('/').map(|(at, _)| at).collect()
        };
        let directories: BTreeSet<&str> =
            paths.iter().flat_map(|path| ends(path).into_iter().map(|end| &path[..end])).collect();
        // The mark itself may be one Git ignores: it is looked for on disk.
        let is = |directory: &&str| marks.iter().any(|mark| is_marked(root, directory, mark));
        let mut found: Vec<Self> = Vec::new();
        for directory in directories.into_iter().filter(is) {
            if !found.iter().any(|outer| within(&outer.directory, directory)) {
                let count = paths.iter().filter(|path| within(directory, path)).count();
                found.push(Self { directory: directory.to_owned(), count });
            }
        }
        found
    }
}

/// Whether `directory` is what `mark` is about: `deps` is one of that name, `deps/list.txt` one
/// of that name with that file in it, `*/deps.txt` any with it.
fn is_marked(root: &Path, directory: &str, mark: &str) -> bool {
    let (name, file) = mark.split_once('/').map_or((mark, None), |(name, file)| (name, Some(file)));
    let is = name == "*" || directory.rsplit('/').next() == Some(name);
    is && file.is_none_or(|file| root.join(directory).join(file).is_file())
}
