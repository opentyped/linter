use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use super::{counts::CountMap, ending::Ending};

/// One line of files in a section of the gaps: a directory that stands for its files, or a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Entry<'a> {
    /// A directory, `new/`, and how many of its files end in what.
    Directory(&'a str, CountMap<Ending<'a>>),
    /// A file, `a.sh`.
    File(&'a str),
}

impl<'a> Entry<'a> {
    /// The entries of `chosen`, files of `all`, by their paths: each directory as large as it can be, not the
    /// root, of which every file in `all` is chosen; and each chosen file in none such.
    pub(super) fn fold(chosen: &[&'a str], all: &[&'a str]) -> Vec<Self> {
        let (of_chosen, of_all) = (directories(chosen), directories(all));
        // A file is told by the largest directory it is in of which every file is chosen, or else by itself.
        let told_by = |path: &'a str| {
            let whole = |directory: &&str| of_chosen.get(directory) == of_all.get(directory);
            above(path).find(whole).unwrap_or(path)
        };
        let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for path in chosen {
            groups.entry(told_by(path)).or_default().push(path);
        }
        groups.into_iter().map(|(path, paths)| Self::of(path, &paths)).collect()
    }

    /// The entry of `path`, a directory when it ends in `/`, that tells of `paths`.
    fn of(path: &'a str, paths: &[&'a str]) -> Self {
        if path.ends_with('/') {
            Self::Directory(path, paths.iter().copied().map(Ending::from).collect())
        } else {
            Self::File(path)
        }
    }
}

/// How many of `paths` each directory has, at any depth.
fn directories<'a>(paths: &[&'a str]) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for directory in paths.iter().flat_map(|path| above(path)) {
        *counts.entry(directory).or_default() += 1;
    }
    counts
}

/// The directories `path` is in, the outermost first, each with its `/`: `new/`, `new/deep/`.
fn above(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(move |(at, _)| &path[..=at])
}

/// `new/: 2 .ts, 1 .sql`, or `a.sh`.
impl Display for Entry<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Directory(path, endings) => write!(f, "{path}: {endings}"),
            Self::File(path) => f.write_str(path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Entry;

    #[test]
    fn a_directory_stands_for_its_files_when_all_are_chosen() {
        let all = [
            "a.sh",
            "new/deep/a.ts",
            "new/b.sql",
            "sdk/graph/a.rs",
            "sdk/graph/new/a.rs",
            "sdk/lost/a.rs",
        ];
        let entries = |chosen: &[&str]| -> Vec<String> {
            Entry::fold(chosen, &all).iter().map(ToString::to_string).collect()
        };
        assert_eq!(
            entries(&["a.sh", "new/deep/a.ts", "new/b.sql"]),
            ["a.sh", "new/: 1 .sql, 1 .ts"]
        );
        assert_eq!(
            entries(&["sdk/graph/new/a.rs", "sdk/lost/a.rs"]),
            ["sdk/graph/new/: 1 .rs", "sdk/lost/: 1 .rs"]
        );
    }
}
