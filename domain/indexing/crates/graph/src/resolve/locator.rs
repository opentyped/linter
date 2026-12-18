//! Where a path leads, where files are modules: to a module, and through what it passes on from
//! others.

use std::collections::HashSet;

use itertools::Itertools as _;
use lang::{
    DeclarationId, Language,
    definition::modules::{Anchor, Home},
    unit::declaration::Kind,
};
use word::path::{parent, within};

use super::{Export, Resolution, Resolver, Role, Site, Want};
use crate::{
    Name, Origin,
    module::{Modules, Place},
    package::Borders,
    symbol::{Import, ImportMap},
};

/// Where `path`, written at `site` and wanted as `want`, leads; then `more` inside it.
pub(crate) fn lead(
    resolver: &Resolver,
    site: Site,
    want: Want,
    path: &lang::Name,
    more: &[String],
) -> Resolution {
    let (modules, borders) = (&resolver.modules, &resolver.borders);
    let own = if want.role == Role::Path { None } else { near(modules, site, path, more) };
    let Some(place) = own.or_else(|| locate(modules, borders, site, path, more)) else {
        return unplaced(resolver, site, path);
    };
    let (here, own) =
        (site.language.definition.modules.home, place.file(site.units.file_of(site.from)));
    let whole = (place.rest.is_empty() && here != Home::Namespace).then(|| {
        // A module of several files is none of them: the first only says where it is.
        let one = place.files.len() == 1;
        if one { Resolution::file(resolver.units, own) } else { Resolution::File(own) }
    });
    let declared = || {
        let node = place.declared(resolver.units, &resolver.table.nested)?;
        Some(declared(resolver, &place, node))
    };
    // A namespace can be in many files: only a declaration says which. All of it is in each of
    // them; something in it that none declares is not known.
    let spread = || {
        (here == Home::Namespace && place.files.len() > 1).then(|| {
            if place.rest.is_empty() {
                Resolution::Several(place.files.to_vec())
            } else {
                Resolution::UNKNOWN
            }
        })
    };
    whole.or_else(declared).or_else(spread).unwrap_or_else(|| passed_on(resolver, own, &place))
}

/// Where `path`, at `site`, leads where it is of no module here: which package of the project
/// it is of is certain, where what it names there is not, for what that package offers may be
/// there only once it is built; else what is outside.
fn unplaced(resolver: &Resolver, site: Site, path: &lang::Name) -> Resolution {
    let (borders, file) = (&resolver.borders, site.units.file_of(site.from));
    let Some((own, _)) = borders.longest(site.language, file, &path.text) else {
        return Resolution::Outside(borders.outside(site.language, file, &path.text));
    };
    let file = resolver.units.get_by_path(&own.path);
    file.map_or(Resolution::UNKNOWN, |file| Resolution::file(resolver.units, file))
}

/// The declaration `node` that `place` has; a module in a file is as far as a name leads that
/// the module only passes on.
fn declared(resolver: &Resolver, place: &Place, node: DeclarationId) -> Resolution {
    let module = resolver.units.declaration(node).syntax.kind == Kind::Module;
    let origins = if module { Trail::default().passed(resolver, place) } else { Vec::new() };
    Resolution::passes(node, origins)
}

/// What the files of `place`, `own` among them, pass on from others, each looked at once.
fn passed_on(resolver: &Resolver, own: u32, place: &Place) -> Resolution {
    match Trail::default().follow(resolver, place) {
        Some(to) => Resolution::Reexport(own, Export::Declaration(to)),
        None => Resolution::reexport(own, Trail::default().passed(resolver, place)),
    }
}

/// The file of the project `path`, imported at `site`, is by its path: from the directory of
/// the file where the language says so, else by a name the project has for it.
pub(crate) fn file(resolver: &Resolver, site: Site, path: &lang::Name) -> Option<u32> {
    let imports = &site.language.definition.modules;
    let first = imports.split(&path.text, &imports.separator).into_iter().next()?;
    if imports.home == Home::Directory && imports.roots.contains_key(&first) {
        return resolver.units.beside(site.file(), &path.text);
    }
    let (file, units) = (&site.file().path, resolver.units);
    resolver.borders.aliased(site.language, file, &path.text, |path| units.get_by_path(path))
}

/// How a file passes on what it names by a name: through the imports that give the name, else
/// through its imports of everything that pass on what they import.
enum Relay<'a> {
    /// These imports give the name.
    Occurrence(Vec<Import<'a>>),
    /// These imports of everything may.
    Opened(Vec<Import<'a>>),
}

impl<'a> Relay<'a> {
    /// That of the declaration `root`, as `resolver` knows it, for `name`.
    fn of(resolver: &Resolver<'a>, root: DeclarationId, name: &str) -> Self {
        let units = resolver.units;
        let mut given = resolver.table.imports.innermost(units, root, name);
        given.retain(|import| import.passed);
        if !given.is_empty() {
            return Self::Occurrence(given);
        }
        Self::Opened(ImportMap::opening(units, root, name).filter(|one| one.passed).collect())
    }
}

/// Where a search through what files pass on was already.
#[derive(Default)]
pub(crate) struct Trail<'a> {
    places: HashSet<(u32, Vec<String>)>,
    opened: HashSet<Import<'a>>,
}

impl<'a> Trail<'a> {
    /// The declaration of another file that what `place` names is, where its files only pass it
    /// on; nothing when that is not one, or not certain.
    fn follow(&mut self, resolver: &Resolver<'a>, place: &Place) -> Option<DeclarationId> {
        let units = resolver.units;
        for at in place.files.iter() {
            let language = units.files[*at as usize].language.as_deref()?;
            if !self.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let names = units.declared_as(*at, &place.rest);
            let relay = Relay::of(resolver, units.root(*at), names.first()?);
            let found = self.declarations(resolver, language, relay, &names);
            if let Ok(found) = found.into_iter().all_equal_value() {
                return Some(found);
            }
        }
        None
    }

    /// The declarations that `names` are through `relay`, in `language`: by the imports that give
    /// the first, or by each import of everything not looked through yet.
    fn declarations(
        &mut self,
        resolver: &Resolver<'a>,
        language: &Language,
        relay: Relay<'a>,
        names: &[String],
    ) -> Vec<DeclarationId> {
        match relay {
            Relay::Occurrence(given) => {
                let mut to = |one| self.declared(resolver, language, one, &names[1..]);
                given.into_iter().filter_map(&mut to).collect()
            }
            Relay::Opened(opens) => {
                let opens: Vec<Import> = opens.into_iter().filter(|one| self.open(*one)).collect();
                opens
                    .into_iter()
                    .filter_map(|one| self.declared(resolver, language, one, names))
                    .collect()
            }
        }
    }

    /// The declaration `rest` is in what `import`, in `language`, leads to, or what that passes on.
    fn declared(
        &mut self,
        resolver: &Resolver<'a>,
        language: &Language,
        import: Import,
        rest: &[String],
    ) -> Option<DeclarationId> {
        let units = resolver.units;
        let site = Site::new(units, import.declaration, language);
        let place = locate(&resolver.modules, &resolver.borders, site, import.bound(), rest)?;
        let whole = place.rest.is_empty().then(|| units.root(place.files[0]));
        let declared = || place.declared(units, &resolver.table.nested);
        whole.or_else(declared).or_else(|| self.follow(resolver, &place))
    }

    /// What `place` names that its files only pass on, and that is of no file here: as the last
    /// of them imports it, or each, when that is one of several. When several give all they have
    /// and any could have it, none is certain.
    fn passed(&mut self, resolver: &Resolver<'a>, place: &Place) -> Vec<Origin> {
        let units = resolver.units;
        for at in place.files.iter() {
            let Some(language) = units.files[*at as usize].language.as_deref() else { continue };
            let rest = units.declared_as(*at, &place.rest);
            let Some((root, rest)) = deepest(resolver, *at, &rest) else { continue };
            if !self.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let relay = Relay::of(resolver, root, &rest[0]);
            if let Some(origins) = self.outside(resolver, language, relay, rest) {
                return origins;
            }
        }
        Vec::new()
    }

    /// What `rest` is outside the project through `relay`, in `language`: all the imports that give
    /// its first part pass on; else the one import of everything that passes something on, or
    /// nothing certain.
    fn outside(
        &mut self,
        resolver: &Resolver<'a>,
        language: &Language,
        relay: Relay<'a>,
        rest: &[String],
    ) -> Option<Vec<Origin>> {
        match relay {
            Relay::Occurrence(given) => {
                let mut from = |one| self.origins(resolver, language, one, &rest[1..]);
                Some(given.into_iter().flat_map(&mut from).collect())
            }
            Relay::Opened(opens) => {
                let mut from = |one| {
                    if self.open(one) {
                        self.origins(resolver, language, one, rest)
                    } else {
                        Vec::new()
                    }
                };
                let opened = opens.into_iter().map(&mut from);
                opened.filter(|origins| !origins.is_empty()).exactly_one().ok()
            }
        }
    }

    /// What `rest` is outside the project in what `import`, in `language`, leads to: what that
    /// passes on, or, where it leads to no file here, what it imports.
    fn origins(
        &mut self,
        resolver: &Resolver<'a>,
        language: &Language,
        import: Import,
        rest: &[String],
    ) -> Vec<Origin> {
        let site = Site::new(resolver.units, import.declaration, language);
        let (modules, borders) = (&resolver.modules, &resolver.borders);
        let Some(place) = locate(modules, borders, site, import.bound(), rest) else {
            let name = Name::of(&language.definition.modules, import.bound(), rest);
            let file = resolver.units.file_of(import.declaration);
            let outside = borders.outside(language, file, &import.bound().text);
            return vec![Origin { name, outside }];
        };
        self.passed(resolver, &place)
    }

    /// Whether `open`, an import of everything, is not being looked through yet. What is in it
    /// by a longer name is not: it would be asked what its own path is.
    fn open(&mut self, open: Import<'a>) -> bool {
        self.opened.insert(open)
    }
}

/// The innermost module written in the file at `at` that `rest` leads into, and what is left
/// of that; nothing when all of it is declared there.
fn deepest<'r>(
    resolver: &Resolver,
    at: u32,
    rest: &'r [String],
) -> Option<(DeclarationId, &'r [String])> {
    let names: Vec<&str> = rest.iter().map(String::as_str).collect();
    let mut root = resolver.units.root(at);
    for used in 1..=names.len() {
        let Some(node) = resolver.table.nested.get(at, &names[..used]) else {
            return Some((root, &rest[used - 1..]));
        };
        if resolver.units.declaration(node).syntax.kind != Kind::Module {
            return None;
        }
        root = node;
    }
    None
}

/// The module of `modules` that `path`, a name written in code at `site`, leads to from the
/// namespace it is in, where a declared namespace is a module; then `more` inside it. An import
/// is from the root.
fn near<'a>(
    modules: &'a Modules,
    site: Site,
    path: &lang::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let imports = &site.language.definition.modules;
    let parts = imports.split(&path.text, &imports.separator);
    let rooted = path.rooted || parts.first().is_some_and(|one| imports.roots.contains_key(one));
    let named = |_: &String| imports.home == Home::Namespace && !rooted;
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
    path: &lang::Name,
    more: &[String],
) -> Option<Place<'a>> {
    let imports = &site.language.definition.modules;
    let map = modules.of(site.language)?;
    let parts = imports.split(&path.text, &imports.separator);
    let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
    let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
    let here = site.start(modules.name(site.units.file_of(site.from)))?;
    if path.rooted {
        let found = if imports.home == Home::Namespace { map.longest("", &all, 1) } else { None };
        return found.or_else(|| packaged(modules, borders, site, &parts, &rest));
    }
    let roots: Vec<Anchor> =
        parts.iter().map_while(|part| imports.roots.get(part).copied()).collect();
    if !roots.is_empty() {
        let base = roots.iter().fold(here, |base, root| match root {
            Anchor::Home => base,
            Anchor::Parent => parent(&base).to_owned(),
            Anchor::Package => source(borders, site).unwrap_or(base),
        });
        return map.under(imports, &base, &parts[roots.len()..], &rest);
    }
    let beside = match imports.home {
        Home::Module => map.longest(&here, &all, 1),
        Home::Namespace => map.longest("", &all, 1),
        // Where a path with no root is from here too, nothing is that root.
        Home::Directory if imports.roots.contains_key("") => {
            map.under(imports, &here, &parts, &rest)
        }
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
    let imports = &site.language.definition.modules;
    let map = modules.of(site.language)?;
    if imports.home == Home::Directory && imports.submodules {
        let under = |source: &str| map.under(imports, source, parts, rest);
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
    let text = parts.join(&imports.separator);
    let (package, name) = borders.longest(site.language, site.units.file_of(site.from), &text)?;
    let after = imports.split(&text[name..], &imports.separator);
    if let Some(files) = modules.exported(site.units, package, &after.join(&imports.separator)) {
        let files = Some(files).filter(|files| !files.is_empty())?;
        return Some(Place { files: files.into(), rest: rest.to_vec() });
    }
    let mut sources = package.manifest.layout.roots.iter();
    let place = sources.find_map(|source| map.under(imports, source, &after, rest));
    // The package is certain even when what is named in it is not.
    place.or_else(|| {
        let entry = package.manifest.layout.roots.iter().map(|source| map.get(source));
        let files = entry.into_iter().find(|files| !files.is_empty())?;
        Some(Place { files: files.into(), rest: Vec::new() })
    })
}

/// Where the modules of the package that `site` is in start, as `borders` has it, when it is one of them.
fn source(borders: &Borders, site: Site) -> Option<String> {
    let path = &site.file().path;
    let package = borders.of_file(site.units.file_of(site.from))?;
    let inside = |source: &&String| within(source, path);
    package.program(path).or_else(|| package.manifest.layout.roots.iter().find(inside).cloned())
}
