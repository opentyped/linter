//! The project's packages, as the code of each file may reach them: the package it is in, those it sees, and
//! those a name it writes starts with.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

use itertools::Itertools as _;
use lang::Language;
use packaging::{Dependency, Linking, Package, Source, Visibility, alias};
use pathfinding::directed::dfs::dfs_reach;
use relative_path::RelativePath;
use text::starts;

use crate::{File, FileId, Outside};

/// Of each file of the project, the package it is in and the one that bounds what its code sees,
/// where a manifest does; and the names the project has for paths of its own.
pub(crate) struct Borders<'a> {
    all: &'a [Package],
    /// By family of languages.
    aliases: &'a HashMap<String, alias::Files>,
    /// The files of the project.
    files: &'a [File],
    /// The package each file is in.
    holders: Vec<Option<&'a Package>>,
    /// Of each file, the bounded one it is in.
    bounds: Vec<Option<usize>>,
    /// Of each bounded one, those it sees, itself too.
    sees: Vec<HashSet<usize>>,
}

/// The one of `all` that `file` is in: the package of its manifest, else the nearest of its
/// language whose directory holds it.
pub(crate) fn holding<'a>(all: &'a [Package], file: &File) -> Option<&'a Package> {
    let own = all.iter().find(|one| one.path == file.path);
    own.or_else(|| around(all, file.language.as_ref()?, &file.path).first().copied())
}

/// Those of `all` of `language` whose directory the file at `path` is in, the nearest first.
fn around<'a>(all: &'a [Package], language: &Language, path: &str) -> Vec<&'a Package> {
    let mut around: Vec<_> =
        all.iter().filter(|one| one.is_of_family(language) && one.holds(path)).collect();
    around.sort_by_key(|package| Reverse(package.directory().len()));
    around
}

impl<'a> Borders<'a> {
    /// Those of `all`, the packages of the project of `files`, with its `aliases`.
    pub(crate) fn new(
        all: &'a [Package],
        aliases: &'a HashMap<String, alias::Files>,
        files: &'a [File],
    ) -> Self {
        let holders = files.iter().map(|file| holding(all, file)).collect();
        let (bounds, sees) = Self::bounded(all, files);
        Self { all, aliases, files, holders, bounds, sees }
    }

    /// Of each of `files`, the package of `all` that bounds what its code sees, by its number;
    /// and of each such package, those it sees.
    fn bounded(all: &[Package], files: &[File]) -> (Vec<Option<usize>>, Vec<HashSet<usize>>) {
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
        let bounds = files.iter().map(|file| {
            let family = file.language.as_ref()?.definition.family();
            let mut above = RelativePath::new(&file.path).ancestors().skip(1);
            above.find_map(|directory| known.get(&(family, directory.as_str())).copied())
        });
        let reached = |one| dfs_reach(one, |at: &usize| direct[*at].iter().copied()).collect();
        (bounds.collect(), (0..direct.len()).map(reached).collect())
    }

    /// The package the file `file` is in.
    pub(crate) fn of_file(&self, file: FileId) -> Option<&'a Package> {
        self.holders[file.index()]
    }

    /// The package whose manifest is at `path`.
    pub(crate) fn get_by_path(&self, path: &str) -> Option<&'a Package> {
        self.all.iter().find(|one| one.path == path)
    }

    /// The packages of `language`.
    pub(crate) fn of(&self, language: &Language) -> impl Iterator<Item = &'a Package> {
        self.all.iter().filter(move |one| one.is_of_family(language))
    }

    /// The package of the project of `language` whose directory is `directory`.
    pub(crate) fn local(&self, language: &Language, directory: &str) -> Option<&'a Package> {
        self.of(language).find(|one| one.directory() == directory)
    }

    /// Which of those whose code sees only what they refer to the file `file` is in.
    pub(crate) fn bound(&self, file: FileId) -> Option<usize> {
        self.bounds[file.index()]
    }

    /// Whether code in the file `from` sees what is in `to`. What is in no bounded package is seen
    /// by all: which it is built into is not said.
    pub(crate) fn sees(&self, from: FileId, to: FileId) -> bool {
        let (Some(from), Some(to)) = (self.bound(from), self.bound(to)) else { return true };
        self.sees[from].contains(&to)
    }

    /// What a manifest around the file `file`, in `language`, needs and `text`, named there,
    /// starts with: of the nearest, or of all around where they reach that far.
    pub(crate) fn dependency(
        &self,
        language: &Language,
        file: FileId,
        text: &str,
    ) -> Option<&'a Dependency> {
        let separator = &language.definition.modules.separator;
        let around = around(self.all, language, &self.files[file.index()].path);
        let far = self.of_file(file)?.manifest.visibility == Visibility::Installed;
        around.into_iter().take(if far { usize::MAX } else { 1 }).find_map(|package| {
            let needs = package.manifest.dependencies.iter();
            let needs =
                needs.filter(|one| one.called.text().is_some_and(|it| starts(text, it, separator)));
            needs.max_by_key(|one| one.called.text().map_or(0, str::len))
        })
    }

    /// The package of the project `text`, named in the file `file`, in `language`, starts with, and
    /// how long its name is. What a manifest around the file needs comes first: it says which one
    /// it means.
    pub(crate) fn longest(
        &self,
        language: &Language,
        file: FileId,
        text: &str,
    ) -> Option<(&'a Package, usize)> {
        let separator = &language.definition.modules.separator;
        if let Some(one) = self.dependency(language, file, text) {
            let Source::Local(directory) = &one.source else { return None };
            let called = one.called.text().map_or(0, str::len);
            return Some((self.local(language, directory)?, called));
        }
        let near = self.of_file(file);
        let reached = |one: &&Package| {
            near.is_none_or(|near| match near.manifest.visibility {
                Visibility::Declared | Visibility::Transitive => near.path == one.path,
                Visibility::Workspace | Visibility::Installed => {
                    let linked = near.linking == Linking::WhenFits && near.shares_workspace(one);
                    linked || near.path == one.path
                }
            })
        };
        let named = self.of(language).filter(reached);
        let named = named.filter(|one| starts(text, one.called(), separator));
        let named: Vec<&Package> = named.collect();
        let longest = named.iter().map(|package| package.called().len()).max()?;
        let named = named.into_iter().filter(|package| package.called().len() == longest);
        // When several share a name, the name does not say which.
        named.exactly_one().ok().map(|package| (package, longest))
    }

    /// Where `text`, named in the file `file` in `language`, leads when it is in no file here: the
    /// package from outside that a manifest around it needs, the root of the language's own
    /// library it starts with, or nothing known.
    pub(crate) fn outside(&self, language: &Language, file: FileId, text: &str) -> Outside {
        if let Some(one) = self.dependency(language, file, text) {
            return match one.source {
                Source::Local(_) => Outside::Unknown,
                _ => Outside::External(one.package.clone()),
            };
        }
        let separator = &language.definition.modules.separator;
        let library = language.definition.package.iter().flat_map(|package| &package.library);
        let mut library = library.filter(|root| starts(text, root, separator));
        library.next().map_or(Outside::Unknown, |root| Outside::Library(root.clone()))
    }

    /// What `find` has where `text`, named in the file at `file` in `language`, is by a name the
    /// project has for it.
    pub(crate) fn aliased<T: PartialEq>(
        &self,
        language: &Language,
        file: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.aliases.get(language.definition.family())?.resolve(file, text, find)
    }
}
