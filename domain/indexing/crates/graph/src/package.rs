//! The packages of the project: which a file is in, and which a name is of.

use std::{cmp::Reverse, collections::HashMap};

use itertools::Itertools as _;
use lang::Language;
use packaging::{Dependency, Linking, Package, Source, Visibility, alias};
use word::path::starts;

use crate::File;

/// The packages of the project, the one each of its files is in, and the names it has for paths
/// of its own.
pub(crate) struct Packages<'a> {
    all: &'a [Package],
    /// By family of languages.
    aliases: &'a HashMap<String, alias::Files>,
    /// The files of the project.
    files: &'a [File],
    /// The package each file is in.
    holders: Vec<Option<&'a Package>>,
}

impl<'a> Packages<'a> {
    /// `all` of the project of `files`, with its `aliases`.
    pub(crate) fn new(
        all: &'a [Package],
        aliases: &'a HashMap<String, alias::Files>,
        files: &'a [File],
    ) -> Self {
        let holders = files.iter().map(|file| Self::holding(all, file)).collect();
        Self { all, aliases, files, holders }
    }

    /// The one of `all` that `file` is in: the package of its manifest, else the nearest of its
    /// language whose directory holds it.
    pub(crate) fn holding(all: &'a [Package], file: &File) -> Option<&'a Package> {
        let own = all.iter().find(|one| one.path == file.path);
        let of_family =
            |one: &&Package| file.language.as_ref().is_some_and(|it| one.is_of_family(it));
        let around = all.iter().filter(of_family).filter(|one| one.holds(&file.path));
        own.or_else(|| around.min_by_key(|one| Reverse(one.directory().len())))
    }

    /// The one the file `file` is in.
    pub(crate) fn of_file(&self, file: u32) -> Option<&'a Package> {
        self.holders[file as usize]
    }

    /// The one whose manifest is at `path`.
    pub(crate) fn get_by_path(&self, path: &str) -> Option<&'a Package> {
        self.all.iter().find(|one| one.path == path)
    }

    /// Those of `language`.
    pub(crate) fn of(&self, language: &Language) -> impl Iterator<Item = &'a Package> {
        self.all.iter().filter(move |one| one.is_of_family(language))
    }

    /// Those whose directory the file at `path` is in, the nearest first.
    fn around(&self, language: &Language, path: &str) -> Vec<&'a Package> {
        let mut around: Vec<_> = self.of(language).filter(|one| one.holds(path)).collect();
        around.sort_by_key(|package| Reverse(package.directory().len()));
        around
    }

    /// What a manifest around the file `file`, in `language`, needs and `text`, named there,
    /// starts with: of the nearest, or of all around where they reach that far.
    pub(crate) fn dependency(
        &self,
        language: &Language,
        file: u32,
        text: &str,
    ) -> Option<&'a Dependency> {
        let separator = &language.definition.imports.separator;
        let around = self.around(language, &self.files[file as usize].path);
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
        file: u32,
        text: &str,
    ) -> Option<(&'a Package, usize)> {
        let separator = &language.definition.imports.separator;
        if let Some(one) = self.dependency(language, file, text) {
            let Source::Local(directory) = &one.source else { return None };
            let called = one.called.text().map_or(0, str::len);
            return Some((self.of(language).find(|one| one.directory() == directory)?, called));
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
