//! Map an import path to candidate files and the remaining names inside them.

use itertools::Itertools as _;
use lang::definition::modules::{Anchor, Home};
use relative_path::RelativePath;

use super::{Borders, Environment, Site};
use crate::module::{Modules, Place};
use crate::symbol::Import;
use lang::DeclarationId;

/// The module of `modules` that `path`, a name written in code at `site`, leads to from the
/// namespace it is in, where a declared namespace is a module; then `more` inside it. An import
/// is from the root.
pub(super) fn in_namespace<'a>(
    modules: &'a Modules,
    site: Site,
    path: &lang::unit::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let system = &site.language.definition.modules;
    let parts = system.split(&path.text, &system.separator);
    let rooted = path.rooted || parts.first().is_some_and(|one| system.roots.contains_key(one));
    let named = |_: &String| system.home == Home::Namespace && !rooted;
    let here = site.start(modules.name(site.units.file_of(site.from))).filter(named)?;
    let all: Vec<String> =
        parts.into_iter().chain(path.member.clone()).chain(more.to_vec()).collect();
    modules.of(site.language)?.longest(&here, &all, 1)
}

/// The module of `modules` that `path`, imported at `site`, leads to, then `more` inside it: from
/// the root, from where `site` is, by a name the project has for it, or in one of the packages `borders` has.
pub(crate) fn locate<'a>(
    modules: &'a Modules,
    borders: &Borders,
    site: Site,
    path: &lang::unit::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let system = &site.language.definition.modules;
    let map = modules.of(site.language)?;
    let parts = system.split(&path.text, &system.separator);
    let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
    let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
    let here = site.start(modules.name(site.units.file_of(site.from)))?;
    if path.rooted {
        let found = if system.home == Home::Namespace { map.longest("", &all, 1) } else { None };
        return found.or_else(|| packaged(modules, borders, site, &parts, &rest));
    }
    let roots: Vec<Anchor> =
        parts.iter().map_while(|part| system.roots.get(part).copied()).collect();
    if !roots.is_empty() {
        let base = ModuleOrigin { borders, site }.anchored(here, &roots);
        return map.under(system, &base, &parts[roots.len()..], &rest);
    }
    let beside = match system.home {
        Home::Module => map.longest(&here, &all, 1),
        Home::Namespace => map.longest("", &all, 1),
        // Where a path with no root is from here too, nothing is that root.
        Home::Directory if system.roots.contains_key("") => map.under(system, &here, &parts, &rest),
        Home::Directory | Home::Nothing => None,
    };
    let aliased = || {
        let find = |path: &str| modules.at(site.units, site.language, path);
        let files = borders.aliased(site.language, &site.file().path, &path.text, find)?;
        Some(Place { files: files.into(), rest: rest.clone() })
    };
    beside.or_else(aliased).or_else(|| packaged(modules, borders, site, &parts, &rest))
}

/// The module of `modules` at `parts` in the package of `borders` they start with, or, where
/// paths are from the root of any, in the first that has it; then `rest` inside it.
fn packaged<'a>(
    modules: &'a Modules,
    borders: &Borders,
    site: Site,
    parts: &[String],
    rest: &[String],
) -> Option<Place<'a>> {
    let system = &site.language.definition.modules;
    let map = modules.of(site.language)?;
    if system.home == Home::Directory && system.submodules {
        let under = |source: &str| map.under(system, source, parts, rest);
        let own = borders.of_file(site.units.file_of(site.from));
        let near =
            own.and_then(|own| own.manifest.layout.roots.iter().find_map(|source| under(source)));
        return near.or_else(|| {
            let sources = borders.of(site.language);
            let sources =
                sources.flat_map(|one| one.manifest.layout.roots.iter().map(String::as_str));
            let found = sources.chain([""]).filter_map(under);
            // When several have it, which is meant is for who runs it to know.
            found.dedup_by(|a, b| a.files == b.files).exactly_one().ok()
        });
    }
    let text = parts.join(&system.separator);
    let (package, name) = borders.longest(site.language, site.units.file_of(site.from), &text)?;
    let after = system.split(&text[name..], &system.separator);
    if let Some(files) = modules.exported(site.units, package, &after.join(&system.separator)) {
        let files = Some(files).filter(|files| !files.is_empty())?;
        return Some(Place { files: files.into(), rest: rest.to_vec() });
    }
    let mut sources = package.manifest.layout.roots.iter();
    let place = sources.find_map(|source| map.under(system, source, &after, rest));
    // The package is certain even when what is named in it is not.
    place.or_else(|| {
        let entry = package.manifest.layout.roots.iter().map(|source| map.get(source));
        let files = entry.into_iter().find(|files| !files.is_empty())?;
        Some(Place { files: files.into(), rest: Vec::new() })
    })
}

/// An import and its visibility restriction interpret relative roots at the same site.
struct ModuleOrigin<'r, 'a> {
    borders: &'r Borders<'a>,
    site: Site<'a>,
}

impl ModuleOrigin<'_, '_> {
    fn source(&self) -> Option<String> {
        let Self { borders, site } = *self;
        let path = &site.file().path;
        let package = borders.of_file(site.units.file_of(site.from))?;
        let inside = |source: &&String| RelativePath::new(path).starts_with(source);
        package.program(path).or_else(|| package.manifest.layout.roots.iter().find(inside).cloned())
    }

    /// Apply the configured roots to a logical module, including inline modules.
    fn anchored(&self, here: String, roots: &[Anchor]) -> String {
        roots.iter().fold(here, |base, root| match root {
            Anchor::Home => base,
            Anchor::Parent => path::directory(&base).to_owned(),
            Anchor::Package => self.source().unwrap_or(base),
        })
    }

    fn boundary(&self, modules: &Modules, scope: &str) -> Option<String> {
        let site = self.site;
        let here = site.start(modules.name(site.units.file_of(site.from)))?;
        let system = &site.language.definition.modules;
        let parts = system.split(scope, &system.separator);
        let roots: Vec<_> =
            parts.iter().map_while(|part| system.roots.get(part.trim()).copied()).collect();
        let base = self.anchored(here, &roots);
        let suffix = parts[roots.len()..].iter().map(|part| part.trim());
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
