//! What a package has for others: files by names of its own.

use std::collections::HashSet;

use lang::Language;

use crate::{
    Package,
    index::Index,
    module::{Modules, along},
    pattern::fits,
};

impl Index<'_> {
    /// The file `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, package: &Package) -> Option<u32> {
        let modules = self.modules(&package.language)?;
        let roots = || package.manifest.roots.iter().find_map(|root| modules.get(root).first());
        let entry = match self.offered(package, "") {
            Some(files) => files.first().copied(),
            None => roots().copied(),
        };
        entry.or_else(|| self.path(&package.path))
    }

    /// The files `package` has by `name`, the one that says what is in it first: none when they are
    /// not here, or it has none by that; nothing when it does not say what it has.
    pub(crate) fn offered(&self, package: &Package, name: &str) -> Option<Vec<u32>> {
        let modules = self.modules(&package.language)?;
        let entries = &package.manifest.entries;
        let fitting = entries.iter().filter_map(|entry| Some((fits(&entry.name, name)?, entry)));
        // Of two names that say as much of the start, the longer says more.
        let best = fitting.max_by_key(|((length, _), entry)| (*length, entry.name.len()));
        let mut files = Vec::new();
        if let Some(((_, rest), best)) = best {
            let all = entries.iter().filter(|one| one.name == best.name && !one.path.is_empty());
            for entry in all {
                let path = along(package.directory(), &entry.path.replace('*', rest));
                let found = self.at(&package.language, modules, &path).unwrap_or_default();
                files.extend(found);
            }
        }
        let mut seen = HashSet::new();
        files.retain(|file| seen.insert(*file));
        // One that says what it has has nothing else.
        let closed = entries.iter().any(|one| one.path.is_empty());
        (closed || !files.is_empty()).then_some(files)
    }

    /// The files of the module at `path`, from the root: one by its own name, or without its ending.
    pub(crate) fn at<'m>(
        &self,
        language: &Language,
        modules: &'m Modules,
        path: &str,
    ) -> Option<&'m [u32]> {
        if let Some(at) = self.path(path) {
            let files = modules.get(self.home(at));
            let at = files.iter().position(|one| *one == at)?;
            return Some(&files[at..=at]);
        }
        let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
        modules.exact(language.imports(), "", &parts)
    }
}
