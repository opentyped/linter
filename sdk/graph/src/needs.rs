//! Which package a name is of: what manifests around it need, and where that is taken from.

use std::cmp::Reverse;

use lang::{Here, Path};
use packager::{Dependency, Reach, Source};

use crate::{
    Package, Target,
    index::{Index, Site, only},
    module::{Place, along},
    resolve::starts,
};

impl Index<'_> {
    /// The package from outside that `path` is in, when a manifest around `site` names it.
    pub(crate) fn external(&self, site: Site, path: &Path) -> Target {
        let one = self.needed(site, &path.text).map(|(_, one)| one);
        let outside = one.filter(|one| !matches!(one.source, Source::Directory(_)));
        outside.map_or(Target::Unknown, |one| Target::External(one.package.clone()))
    }

    /// The packages whose directory `site` is in, the nearest first.
    fn nesting(&self, site: Site) -> Vec<&Package> {
        let holds = |one: &&Package| one.speaks(site.language) && one.holds(&site.file.path);
        let mut around: Vec<&Package> = self.packages.iter().filter(holds).collect();
        around.sort_by_key(|package| Reverse(package.directory().len()));
        around
    }

    /// What a manifest around `site` needs and `text` starts with, and what that is called.
    fn needed(&self, site: Site, text: &str) -> Option<(&str, &Dependency)> {
        let separator = &site.language.imports().separator;
        let around = self.nesting(site);
        let far = around.first()?.manifest.reach == Reach::Around;
        around.into_iter().take(if far { usize::MAX } else { 1 }).find_map(|package| {
            let needs = package.manifest.dependencies.iter();
            let needs = needs.filter_map(|one| Some((one.called.as_deref()?, one)));
            let needs = needs.filter(|(called, _)| starts(text, called, separator));
            needs.max_by_key(|(called, _)| called.len())
        })
    }

    /// The module at `parts` in the package they start with, or, where paths are from the
    /// root of any, in the first that has it.
    pub(crate) fn packaged(
        &self,
        site: Site,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'_>> {
        let imports = &site.language.imports();
        let modules = self.modules(site.language)?;
        let packages = || self.packages.iter().filter(|package| package.speaks(site.language));
        if imports.here == Here::Directory && imports.submodules {
            let under = |source: &str| modules.under(imports, source, parts, rest);
            let own = packages().filter(|package| package.holds(&site.file.path));
            let own = own.max_by_key(|package| package.directory().len());
            let near =
                own.and_then(|own| own.manifest.roots.iter().find_map(|source| under(source)));
            return near.or_else(|| {
                let sources =
                    packages().flat_map(|one| one.manifest.roots.iter().map(String::as_str));
                let mut found: Vec<Place> = sources.chain([""]).filter_map(under).collect();
                found.dedup_by(|a, b| a.files == b.files);
                // When several have it, which is meant is for who runs it to know.
                found.pop().filter(|_| found.is_empty())
            });
        }
        let text = parts.join(&imports.separator);
        let (package, name) = self.meant(site, &text)?;
        let after = imports.split(&text[name..], &imports.separator);
        // What the package itself says is at that name.
        let entries = package.manifest.entries.iter();
        let entries = entries.filter(|entry| entry.name == after.join(&imports.separator));
        let files = entries.filter_map(|entry| self.path(&along(package.directory(), &entry.path)));
        if let Some(file) = only(files) {
            let files = modules.get(self.home(file));
            let at = files.iter().position(|one| *one == file)?;
            return Some(Place { files: &files[at..=at], rest: rest.to_vec() });
        }
        let mut sources = package.manifest.roots.iter();
        let place = sources.find_map(|source| modules.under(imports, source, &after, rest));
        // The package is certain even when what is named in it is not.
        place.or_else(|| {
            let entry = package.manifest.roots.iter().map(|source| modules.get(source));
            let files = entry.into_iter().find(|files| !files.is_empty())?;
            Some(Place { files, rest: Vec::new() })
        })
    }

    /// The package of the project `text`, at `site`, starts with, and how long its name is. What
    /// a manifest around `site` needs comes first: it says which one it means.
    fn meant(&self, site: Site, text: &str) -> Option<(&Package, usize)> {
        let separator = &site.language.imports().separator;
        let speaks = |package: &&Package| package.speaks(site.language);
        if let Some((called, one)) = self.needed(site, text) {
            let Source::Directory(directory) = &one.source else { return None };
            let mut all = self.packages.iter().filter(speaks);
            return Some((all.find(|one| one.directory() == directory)?, called.len()));
        }
        let near = self.nesting(site).into_iter().next();
        let reached = |one: &&Package| {
            near.is_none_or(|near| match near.manifest.reach {
                Reach::Needed => near.path == one.path,
                Reach::Together | Reach::Around => {
                    let linked = near.links == Some(true) && near.is_beside(one);
                    linked || near.path == one.path
                }
            })
        };
        let named = self.packages.iter().filter(speaks).filter(reached);
        let named = named.filter(|one| starts(text, one.called(), separator));
        let named: Vec<&Package> = named.collect();
        let longest = named.iter().map(|package| package.called().len()).max()?;
        let mut named = named.into_iter().filter(|package| package.called().len() == longest);
        // When several share a name, the name does not say which.
        named.next().filter(|_| named.next().is_none()).map(|package| (package, longest))
    }
}
