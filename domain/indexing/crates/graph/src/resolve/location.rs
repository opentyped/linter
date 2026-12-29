//! Map an import path to candidate files and the remaining names inside them.

use itertools::Itertools as _;
use lang::definition::modules::{Anchor, Home};
use relative_path::RelativePath;

use super::{Borders, Environment, Site};
use crate::module::{Modules, Place};
use crate::symbol::Import;
use lang::DeclarationId;

/// Only unrooted names can start in the enclosing namespace. Imports start at the root.
pub(super) fn in_namespace<'a>(
    modules: &'a Modules,
    site: Site,
    path: &lang::unit::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let system = &site.language.definition.modules;
    if system.home != Home::Namespace || path.rooted {
        return None;
    }
    let mut parts = system.split(&path.text, &system.separator);
    if parts.first().is_some_and(|part| system.roots.contains_key(part)) {
        return None;
    }
    let namespace = modules.name(site.units.file_of(site.from));
    parts.extend(path.member.iter().chain(more).cloned());
    modules.of(site.language)?.longest(namespace, &parts, 1)
}

/// Rooted paths skip local names and aliases. An explicit relative root rules out fallback.
pub(crate) fn locate<'a>(
    modules: &'a Modules,
    borders: &Borders,
    site: Site,
    path: &lang::unit::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let system = &site.language.definition.modules;
    let map = modules.of(site.language)?;
    let origin = ModuleOrigin { borders, site };
    let here = site.start(modules.name(site.units.file_of(site.from)))?;
    let mut all = system.split(&path.text, &system.separator);
    let module_end = all.len();
    all.extend(path.member.iter().chain(more).cloned());
    let (parts, rest) = all.split_at(module_end);
    let packaged = || origin.packaged(modules, parts, rest);
    if path.rooted {
        let found = if system.home == Home::Namespace { map.longest("", &all, 1) } else { None };
        return found.or_else(packaged);
    }
    let (here, used) = origin.anchored(here, parts.iter().map(String::as_str))?;
    if used > 0 {
        return map.under(system, &here, &parts[used..], rest);
    }
    let beside = match system.home {
        Home::Module => map.longest(&here, &all, 1),
        Home::Namespace => map.longest("", &all, 1),
        Home::Directory if system.roots.contains_key("") => map.under(system, &here, parts, rest),
        Home::Directory | Home::Nothing => None,
    };
    let aliased = || {
        let find = |path: &str| modules.at(site.units, site.language, path);
        let files = borders.aliased(site.language, &site.file().path, &path.text, find)?;
        Some(Place { files: files.into(), rest: rest.to_vec() })
    };
    beside.or_else(aliased).or_else(packaged)
}

/// The importing site determines package search and the meaning of relative roots.
struct ModuleOrigin<'r, 'a> {
    borders: &'r Borders<'a>,
    site: Site<'a>,
}

impl ModuleOrigin<'_, '_> {
    fn packaged<'a>(
        &self,
        modules: &'a Modules,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'a>> {
        let Self { borders, site } = *self;
        let system = &site.language.definition.modules;
        let map = modules.of(site.language)?;
        let file = site.units.file_of(site.from);
        if system.home == Home::Directory && system.submodules {
            // Search the importing package first. Other roots must agree on the files.
            let under = |source: &str| map.under(system, source, parts, rest);
            if let Some(own) = borders.of_file(file)
                && let Some(place) = own.manifest.layout.roots.iter().find_map(|root| under(root))
            {
                return Some(place);
            }
            let roots = borders.of(site.language).flat_map(|one| &one.manifest.layout.roots);
            let found = roots.map(String::as_str).chain([""]).filter_map(under);
            return found.dedup_by(|a, b| a.files == b.files).exactly_one().ok();
        }
        let text = parts.join(&system.separator);
        let (package, name) = borders.longest(site.language, file, &text)?;
        let after = system.split(&text[name..], &system.separator);
        if let Some(files) = modules.exported(site.units, package, &after.join(&system.separator)) {
            // An empty export blocks fallback to the package's source files.
            return (!files.is_empty()).then(|| Place { files: files.into(), rest: rest.to_vec() });
        }
        let roots = &package.manifest.layout.roots;
        let place = roots.iter().find_map(|root| map.under(system, root, &after, rest));
        // Keep the package entry when only the package is certain.
        place.or_else(|| {
            let files = roots.iter().map(|root| map.get(root)).find(|files| !files.is_empty())?;
            Some(Place { files: files.into(), rest: Vec::new() })
        })
    }

    fn source(&self) -> Option<String> {
        let Self { borders, site } = *self;
        let path = &site.file().path;
        let package = borders.of_file(site.units.file_of(site.from))?;
        let inside = |source: &&String| RelativePath::new(path).starts_with(source);
        package.program(path).or_else(|| package.manifest.layout.roots.iter().find(inside).cloned())
    }

    /// Apply leading roots and count them, stopping if a parent is above the repository.
    fn anchored<'p>(
        &self,
        here: String,
        parts: impl Iterator<Item = &'p str>,
    ) -> Option<(String, usize)> {
        let roots = &self.site.language.definition.modules.roots;
        parts.map_while(|part| roots.get(part)).try_fold((here, 0), |(base, used), root| {
            let base = match root {
                Anchor::Home => base,
                Anchor::Parent => RelativePath::new(&base).parent()?.to_string(),
                Anchor::Package => self.source().unwrap_or(base),
            };
            Some((base, used + 1))
        })
    }

    fn boundary(&self, modules: &Modules, scope: &str) -> Option<String> {
        let site = self.site;
        let here = site.start(modules.name(site.units.file_of(site.from)))?;
        let system = &site.language.definition.modules;
        let parts = system.split(scope, &system.separator);
        let names = parts.iter().map(|part| part.trim());
        let (base, used) = self.anchored(here, names.clone())?;
        let suffix = names.skip(used);
        Some(suffix.fold(base, |path, part| RelativePath::new(&path).join(part).into_string()))
    }
}

/// Restricted imports are visible in the named module and all its descendants.
pub(super) fn visible(env: &Environment, from: DeclarationId, import: Import) -> bool {
    let Some(scope) = &import.scope else { return import.passed };
    let units = env.units;
    let Some(language) = units.file(import.declaration).language.as_deref() else { return false };
    let caller = Site::new(units, from, language);
    let Some(caller) = caller.start(env.modules.name(units.file_of(from))) else { return false };
    let site = Site::new(units, import.declaration, language);
    let origin = ModuleOrigin { site, borders: &env.borders };
    origin
        .boundary(&env.modules, scope)
        .is_some_and(|boundary| RelativePath::new(&caller).starts_with(boundary))
}
