//! The packages of the project: which a file is in, and which a name is of.

use std::{cmp::Reverse, collections::HashMap};

use itertools::Itertools as _;
use lang::Language;
use packaging::{Dependency, Linking, Package, Source, Visibility, alias};
use word::path::starts;

use crate::File;

/// The packages of the project, and the names it has for paths of its own.
pub(crate) struct Packages<'a> {
    all: &'a [Package],
    /// By family of languages.
    aliases: &'a HashMap<String, alias::Files>,
}

impl<'a> Packages<'a> {
    pub(crate) const fn new(
        all: &'a [Package],
        aliases: &'a HashMap<String, alias::Files>,
    ) -> Self {
        Self { all, aliases }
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

    /// The directory of the nearest of those whose directory `file` is in.
    pub(crate) fn directory_of(&self, file: &File) -> Option<&'a str> {
        let around = self.around(file.language.as_ref()?, &file.path);
        around.first().map(|one| one.directory())
    }

    /// What a manifest around the file at `file` needs and `text`, named there, starts with: of
    /// the nearest, or of all around where they reach that far.
    pub(crate) fn dependency(
        &self,
        language: &Language,
        file: &str,
        text: &str,
    ) -> Option<&'a Dependency> {
        let separator = &language.definition.imports.separator;
        let around = self.around(language, file);
        let far = around.first()?.manifest.visibility == Visibility::Installed;
        around.into_iter().take(if far { usize::MAX } else { 1 }).find_map(|package| {
            let needs = package.manifest.dependencies.iter();
            let needs =
                needs.filter(|one| one.called.text().is_some_and(|it| starts(text, it, separator)));
            needs.max_by_key(|one| one.called.text().map_or(0, str::len))
        })
    }

    /// The package of the project `text`, named in the file at `file`, starts with, and how long
    /// its name is. What a manifest around the file needs comes first: it says which one it means.
    pub(crate) fn longest(
        &self,
        language: &Language,
        file: &str,
        text: &str,
    ) -> Option<(&'a Package, usize)> {
        let separator = &language.definition.imports.separator;
        if let Some(one) = self.dependency(language, file, text) {
            let Source::Local(directory) = &one.source else { return None };
            let called = one.called.text().map_or(0, str::len);
            return Some((self.of(language).find(|one| one.directory() == directory)?, called));
        }
        let near = self.around(language, file).into_iter().next();
        let reached = |one: &&Package| {
            near.is_none_or(|near| match near.manifest.visibility {
                Visibility::Declared | Visibility::Transitive => near.path == one.path,
                Visibility::Workspace | Visibility::Installed => {
                    let linked = near.links == Linking::WhenFits && near.is_beside(one);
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
        self.aliases.get(language.definition.family())?.find(file, text, find)
    }
}
