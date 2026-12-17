//! What the code of a package sees of the others, where names do not say which they are of.

use std::collections::{HashMap, HashSet};

use manifest::{Reach, Source};

use word::path::above;

use crate::{Graph, Package};

/// The packages with code that sees only those they refer to.
pub(crate) struct Borders {
    /// The one each file is in.
    of_files: Vec<Option<usize>>,
    /// Those each sees, itself too.
    sees: Vec<HashSet<usize>>,
}

impl Borders {
    pub(crate) fn new(graph: &Graph, packages: &[Package]) -> Self {
        // Manifests in one directory share what is in it.
        let mut known: HashMap<(&str, &str), usize> = HashMap::new();
        let bound = || packages.iter().filter(|one| one.manifest.reach == Reach::Through);
        for one in bound() {
            let next = known.len();
            known.entry((one.language.family(), one.directory())).or_insert(next);
        }
        let mut direct = vec![Vec::new(); known.len()];
        for one in bound() {
            let family = one.language.family();
            let others = one.manifest.dependencies.iter().filter_map(|other| match &other.source {
                Source::Directory(directory) => known.get(&(family, directory.as_str())),
                _ => None,
            });
            direct[known[&(family, one.directory())]].extend(others);
        }
        let of_files = graph.files.iter().map(|file| {
            let family = file.language.as_ref()?.family();
            above(&file.path).find_map(|directory| known.get(&(family, directory)).copied())
        });
        Self {
            of_files: of_files.collect(),
            sees: (0..direct.len()).map(|one| reached(&direct, one)).collect(),
        }
    }

    /// Which of them `file` is in.
    pub(crate) fn of(&self, file: u32) -> Option<usize> {
        self.of_files[file as usize]
    }

    /// Whether code in the file `from` sees what is in `to`. What is in no package is seen by all:
    /// which it is built into is not said.
    pub(crate) fn sees(&self, from: u32, to: u32) -> bool {
        let (Some(from), Some(to)) = (self.of(from), self.of(to)) else { return true };
        self.sees[from].contains(&to)
    }
}

/// `one`, what is `direct` from it, and what is from that.
fn reached(direct: &[Vec<usize>], one: usize) -> HashSet<usize> {
    let (mut seen, mut next) = (HashSet::from([one]), vec![one]);
    while let Some(one) = next.pop() {
        next.extend(direct[one].iter().filter(|other| seen.insert(**other)));
    }
    seen
}
