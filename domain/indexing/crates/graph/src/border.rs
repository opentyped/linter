//! The borders between packages whose code sees only what they refer to.

use std::collections::{HashMap, HashSet};

use lang::Language;
use packaging::{Package, Source, Visibility};
use word::path::above;

/// Of each file, the package it is in where a manifest bounds what its code sees, and of each such
/// package, those it sees.
pub(crate) struct Borders {
    /// Of each file, the bounded one it is in.
    bounds: Vec<Option<usize>>,
    /// Of each bounded one, those it sees, itself too.
    sees: Vec<HashSet<usize>>,
}

impl Borders {
    /// Those of `all`, for the files at the paths of `files`, each with its language.
    pub(crate) fn new<'f>(
        all: &[Package],
        files: impl Iterator<Item = (&'f str, Option<&'f Language>)>,
    ) -> Self {
        // Manifests in one directory share what is in it.
        let mut known: HashMap<(&str, &str), usize> = HashMap::new();
        let bound = || all.iter().filter(|one| one.manifest.visibility == Visibility::Transitive);
        for one in bound() {
            let next = known.len();
            known.entry((one.language.definition.family(), one.directory())).or_insert(next);
        }
        let mut direct = vec![Vec::new(); known.len()];
        for one in bound() {
            let family = one.language.definition.family();
            let others = one.manifest.dependencies.iter().filter_map(|other| match &other.source {
                Source::Local(directory) => known.get(&(family, directory.as_str())),
                _ => None,
            });
            direct[known[&(family, one.directory())]].extend(others);
        }
        let bounds = files.map(|(path, language)| {
            let family = language?.definition.family();
            above(path).find_map(|directory| known.get(&(family, directory)).copied())
        });
        let sees = (0..direct.len()).map(|one| reached(&direct, one)).collect();
        Self { bounds: bounds.collect(), sees }
    }

    /// Which of those whose code sees only what they refer to the file `file` is in.
    pub(crate) fn bound(&self, file: u32) -> Option<usize> {
        self.bounds[file as usize]
    }

    /// Whether code in the file `from` sees what is in `to`. What is in no bounded package is seen
    /// by all: which it is built into is not said.
    pub(crate) fn sees(&self, from: u32, to: u32) -> bool {
        let (Some(from), Some(to)) = (self.bound(from), self.bound(to)) else { return true };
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
