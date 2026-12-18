//! The packages of the project: which a file is in, and which a name is of.

use std::cmp::Reverse;

use lang::{Language, Path};
use manifest::{Dependency, Reach, Source};

use word::path::starts;

use crate::{Package, Target, scope::Site};

/// All of them.
#[derive(Clone, Copy)]
pub(crate) struct Packages<'a>(pub(crate) &'a [Package]);

impl<'a> Packages<'a> {
    /// Those of `language`.
    pub(crate) fn of(self, language: &Language) -> impl Iterator<Item = &'a Package> {
        self.0.iter().filter(move |one| one.speaks(language))
    }

    /// Those whose directory the file at `path` is in, the nearest first.
    pub(crate) fn around(self, language: &Language, path: &str) -> Vec<&'a Package> {
        let mut around: Vec<_> = self.of(language).filter(|one| one.holds(path)).collect();
        around.sort_by_key(|package| Reverse(package.directory().len()));
        around
    }

    /// The package from outside that `path` is in, when a manifest around `site` names it; or what of the
    /// language itself it is, when no manifest does.
    pub(crate) fn external(self, site: Site, path: &Path) -> Target {
        if let Some((_, one)) = self.needed(site, &path.text) {
            return match one.source {
                Source::Directory(_) => Target::Unknown,
                _ => Target::External(one.package.clone()),
            };
        }
        let separator = &site.language.imports().separator;
        let library = site.language.definition.package.iter().flat_map(|package| &package.library);
        let mut library = library.filter(|root| starts(&path.text, root, separator));
        library.next().map_or(Target::Unknown, |root| Target::Library(root.clone()))
    }

    /// What a manifest around `site` needs and `text` starts with, and what that is called.
    fn needed(self, site: Site, text: &str) -> Option<(&'a str, &'a Dependency)> {
        let separator = &site.language.imports().separator;
        let around = self.around(site.language, &site.scope.file().path);
        let far = around.first()?.manifest.reach == Reach::Around;
        around.into_iter().take(if far { usize::MAX } else { 1 }).find_map(|package| {
            let needs = package.manifest.dependencies.iter();
            let needs = needs.filter_map(|one| Some((one.called.as_deref()?, one)));
            let needs = needs.filter(|(called, _)| starts(text, called, separator));
            needs.max_by_key(|(called, _)| called.len())
        })
    }

    /// The package of the project `text`, at `site`, starts with, and how long its name is. What
    /// a manifest around `site` needs comes first: it says which one it means.
    pub(crate) fn meant(self, site: Site, text: &str) -> Option<(&'a Package, usize)> {
        let separator = &site.language.imports().separator;
        if let Some((called, one)) = self.needed(site, text) {
            let Source::Directory(directory) = &one.source else { return None };
            let mut all = self.of(site.language);
            return Some((all.find(|one| one.directory() == directory)?, called.len()));
        }
        let near = self.around(site.language, &site.scope.file().path).into_iter().next();
        let reached = |one: &&Package| {
            near.is_none_or(|near| match near.manifest.reach {
                Reach::Needed | Reach::Through => near.path == one.path,
                Reach::Together | Reach::Around => {
                    let linked = near.links == Some(true) && near.is_beside(one);
                    linked || near.path == one.path
                }
            })
        };
        let named = self.of(site.language).filter(reached);
        let named = named.filter(|one| starts(text, one.called(), separator));
        let named: Vec<&Package> = named.collect();
        let longest = named.iter().map(|package| package.called().len()).max()?;
        let mut named = named.into_iter().filter(|package| package.called().len() == longest);
        // When several share a name, the name does not say which.
        named.next().filter(|_| named.next().is_none()).map(|package| (package, longest))
    }
}
