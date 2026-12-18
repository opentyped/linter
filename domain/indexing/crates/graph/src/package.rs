//! The packages of the project: which a file is in, which a name is of, and what the code of one
//! sees of the others.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

use lang::Language;
use manifest::{Dependency, Package, Reach, Settings, Source};
use word::path::{above, starts};

use crate::Target;

/// All of them, and which each file is in where a manifest bounds what its code sees.
pub(crate) struct Packages<'a> {
    all: &'a [Package],
    /// Of each file, the bounded one it is in.
    bounds: Vec<Option<usize>>,
    /// Of each bounded one, those it sees, itself too.
    sees: Vec<HashSet<usize>>,
}

impl<'a> Packages<'a> {
    /// Those of `all`, for the files at the paths of `files`, each with its language.
    pub(crate) fn new<'f>(
        all: &'a [Package],
        files: impl Iterator<Item = (&'f str, Option<&'f Language>)>,
    ) -> Self {
        // Manifests in one directory share what is in it.
        let mut known: HashMap<(&str, &str), usize> = HashMap::new();
        let bound = || all.iter().filter(|one| one.manifest.reach == Reach::Through);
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
        let bounds = files.map(|(path, language)| {
            let family = language?.family();
            above(path).find_map(|directory| known.get(&(family, directory)).copied())
        });
        let sees = (0..direct.len()).map(|one| reached(&direct, one)).collect();
        Self { all, bounds: bounds.collect(), sees }
    }

    /// The one whose manifest is at `path`.
    pub(crate) fn get_by_path(&self, path: &str) -> Option<&'a Package> {
        self.all.iter().find(|one| one.path == path)
    }

    /// Those of `language`.
    pub(crate) fn of(&self, language: &Language) -> impl Iterator<Item = &'a Package> {
        self.all.iter().filter(move |one| one.speaks(language))
    }

    /// Those whose directory the file at `path` is in, the nearest first.
    pub(crate) fn around(&self, language: &Language, path: &str) -> Vec<&'a Package> {
        let mut around: Vec<_> = self.of(language).filter(|one| one.holds(path)).collect();
        around.sort_by_key(|package| Reverse(package.directory().len()));
        around
    }

    /// The package from outside that `text`, named in the file at `file`, is in, when a manifest
    /// around it names it; or what of the language itself it is, when no manifest does.
    pub(crate) fn external(&self, language: &Language, file: &str, text: &str) -> Target {
        if let Some((_, one)) = self.needed(language, file, text) {
            return match one.source {
                Source::Directory(_) => Target::Unknown,
                _ => Target::External(one.package.clone()),
            };
        }
        let separator = &language.imports().separator;
        let library = language.definition.package.iter().flat_map(|package| &package.library);
        let mut library = library.filter(|root| starts(text, root, separator));
        library.next().map_or(Target::Unknown, |root| Target::Library(root.clone()))
    }

    /// What a manifest around the file at `file` needs and `text` starts with, and what that is
    /// called.
    fn needed(
        &self,
        language: &Language,
        file: &str,
        text: &str,
    ) -> Option<(&'a str, &'a Dependency)> {
        let separator = &language.imports().separator;
        let around = self.around(language, file);
        let far = around.first()?.manifest.reach == Reach::Around;
        around.into_iter().take(if far { usize::MAX } else { 1 }).find_map(|package| {
            let needs = package.manifest.dependencies.iter();
            let needs = needs.filter_map(|one| Some((one.called.as_deref()?, one)));
            let needs = needs.filter(|(called, _)| starts(text, called, separator));
            needs.max_by_key(|(called, _)| called.len())
        })
    }

    /// The package of the project `text`, named in the file at `file`, starts with, and how long
    /// its name is. What a manifest around the file needs comes first: it says which one it means.
    pub(crate) fn find_by_name(
        &self,
        language: &Language,
        file: &str,
        text: &str,
    ) -> Option<(&'a Package, usize)> {
        let separator = &language.imports().separator;
        if let Some((called, one)) = self.needed(language, file, text) {
            let Source::Directory(directory) = &one.source else { return None };
            let mut all = self.of(language);
            return Some((all.find(|one| one.directory() == directory)?, called.len()));
        }
        let near = self.around(language, file).into_iter().next();
        let reached = |one: &&Package| {
            near.is_none_or(|near| match near.manifest.reach {
                Reach::Needed | Reach::Through => near.path == one.path,
                Reach::Together | Reach::Around => {
                    let linked = near.links == Some(true) && near.is_beside(one);
                    linked || near.path == one.path
                }
            })
        };
        let named = self.of(language).filter(reached);
        let named = named.filter(|one| starts(text, one.called(), separator));
        let named: Vec<&Package> = named.collect();
        let longest = named.iter().map(|package| package.called().len()).max()?;
        let mut named = named.into_iter().filter(|package| package.called().len() == longest);
        // When several share a name, the name does not say which.
        named.next().filter(|_| named.next().is_none()).map(|package| (package, longest))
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

/// The names the project has for paths of its own, by family of languages.
pub(crate) struct Aliases<'a>(pub(crate) &'a HashMap<String, Settings>);

impl Aliases<'_> {
    /// What `find` has where `text`, named in the file at `file` in `language`, is by a name the
    /// project has for it.
    pub(crate) fn find<T: PartialEq>(
        &self,
        language: &Language,
        file: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.0.get(language.family())?.find(file, text, find)
    }
}
