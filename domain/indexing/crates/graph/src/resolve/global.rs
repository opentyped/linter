//! The lookup where no file is a module: what is declared has one qualified name, and a shorter
//! one where it is written, beside it, and where an import gives it that. Names are looked up from
//! the inside out: what is nearer hides what is further.

use std::{cell::RefCell, collections::HashMap};

use itertools::Itertools as _;
use lang::{
    DeclarationId,
    definition::{
        modules::Anchor,
        scope::{Inheritance, Nesting},
    },
    unit::{declaration::Kind, import::Binding},
};

use super::sight::{self, Sight};
use super::{Qualified, Resolution, Resolver, Role, Site, Supertypes, Want};
use crate::{
    Declaration, Name, Package,
    symbol::{Import, ImportMap},
};

/// What each import of everything is of, by its qualified name, by the file that asks and the
/// import: found while one name is looked up.
#[derive(Default)]
struct SourceMap<'a>(RefCell<HashMap<(u32, Import<'a>), Vec<String>>>);

/// One chase through imports: those it has followed, and what imports of everything are of.
struct Chase<'s, 'a> {
    used: Vec<Import<'a>>,
    sources: &'s SourceMap<'a>,
}

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(
    resolver: &Resolver,
    site: Site,
    want: Want,
    path: &lang::Name,
) -> Option<(Name, Resolution)> {
    let mut found = find(resolver, &SourceMap::default(), site, want, path)?;
    if found.resolution.is_unknown() {
        found.resolution = Resolution::files(Sight { resolver, site }.files(want, &found.path));
    }
    let text = found.path.join(&site.language.definition.modules.separator);
    let module_end = if want.role == Role::Path { text.len() } else { 0 };
    Some((Name { text, module_end }, found.resolution))
}

/// What `path`, wanted as `want`, is at `site`, where `sources` says what imports of everything
/// are of; nothing when it is local.
fn find<'a>(
    resolver: &Resolver<'a>,
    sources: &SourceMap<'a>,
    site: Site<'a>,
    want: Want,
    path: &lang::Name,
) -> Option<Qualified> {
    let parts = split(site, path);
    let first = parts.first()?;
    if want.role.space().is_some_and(|space| site.units.is_local(site.from, space, first, site.at))
    {
        return None;
    }
    Some(lead(resolver, site, want, &parts, &mut Chase { used: Vec::new(), sources }))
}

/// Where `parts`, wanted as `want`, leads from `site`, on `chase`.
fn lead<'a>(
    resolver: &Resolver<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &mut Chase<'_, 'a>,
) -> Qualified {
    let (imports, sight) = (&site.language.definition.modules, Sight { resolver, site });
    let Some(first) = parts.first() else { return Qualified::named(Vec::new()) };
    match imports.roots.get(first) {
        Some(Anchor::Home) => return sight::resolution(sight, want, &site.module(), &parts[1..]),
        Some(Anchor::Package) => return sight::resolution(sight, want, &[], &parts[1..]),
        _ => {}
    }
    let mut unknown = false;
    for around in site.upward() {
        if let Some(found) = sight::right_inside(sight, want, around, parts) {
            return either(resolver, site, parts, found, chase);
        }
        let given = gives(resolver, around, first);
        let itself = |one: &Import| want.role == Role::Path && split(site, one.bound()) == parts;
        let given = given.filter(|one| !chase.used.contains(one) && !itself(one));
        if let Some(import) = given {
            chase.used.push(import);
            let path = [split(site, import.bound()).as_slice(), &parts[1..]].concat();
            return lead(resolver, site.import(&import), want, &path, chase);
        }
        let Some(found) = inherited(resolver, chase.sources, want, around, first) else { continue };
        if !found.resolution.is_unknown() {
            return either(resolver, site, parts, found.inside(&parts[1..]), chase);
        }
        unknown = true;
    }
    if unknown {
        return Qualified::named(parts.to_vec());
    }
    if let Some(path) = given_to_all(resolver, site, first).filter(|path| path != parts) {
        return sight::resolution(sight, want, &[], &[&path, &parts[1..]].concat());
    }
    elsewhere(resolver, site, want, parts, chase)
}

/// `found`, what `parts` are at `site`; unless that is a field called as its type, of which the
/// name may mean either: what is in an enum is of the type, and of others that is not known.
fn either<'a>(
    resolver: &Resolver<'a>,
    site: Site<'a>,
    parts: &[String],
    found: Qualified,
    chase: &mut Chase<'_, 'a>,
) -> Qualified {
    let imports = &site.language.definition.modules;
    let units = resolver.units;
    let is = |id: DeclarationId| {
        let node = units.declaration(id);
        let kind = node.syntax.signature.returns.as_deref().map(|kind| imports.plain(kind));
        let kind = kind.map(|kind| kind.trim_end_matches('?'));
        let last = kind.and_then(|kind| kind.rsplit(imports.separator.as_str()).next());
        node.syntax.kind == Kind::Field
            && node.syntax.name == parts[0]
            && last == Some(&node.syntax.name)
    };
    if !imports.scope.types.either
        || parts.len() == 1
        || !found.resolution.declaration().is_some_and(is)
    {
        return found;
    }
    let of =
        lead(resolver, site, Want::of(Role::Type), &parts[..1], chase).resolution.declaration();
    let of = of.filter(|of| units.declaration(*of).syntax.kind == Kind::Enum);
    match of.map_or(&[][..], |of| resolver.table.members.has(of, &parts[1])) {
        [] => Qualified::named(parts.to_vec()),
        members => {
            Qualified::found(resolver.units, &resolver.table.partial, members).inside(&parts[2..])
        }
    }
}

/// What `name`, wanted as `want`, is of what `of` inherits, when that is a type; the types it
/// extends are looked up where `sources` says what imports of everything are of.
fn inherited<'a>(
    resolver: &Resolver<'a>,
    sources: &SourceMap<'a>,
    want: Want,
    of: &Declaration,
    name: &str,
) -> Option<Qualified> {
    let language = resolver.units.file(of.id).language.as_deref()?;
    let inherits = language.definition.modules.scope.inheritance != Inheritance::Nothing;
    let types = inherits && want.role != Role::Path && of.syntax.kind.is_type();
    let look = |site: Site<'a>, want: Want, path: &lang::Name| {
        find(resolver, sources, site, want, path)?.resolution.declaration()
    };
    types.then(|| Supertypes::of(resolver, of.id, &look).member(want, language, name)).flatten()
}

/// What `parts`, written at `site` and wanted as `want`, is from outside its file: of what is
/// imported with everything of something, beside the file in its namespaces, or by its qualified
/// name.
fn elsewhere<'a>(
    resolver: &Resolver<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &Chase<'_, 'a>,
) -> Qualified {
    let (scope, sight) = (site.language.definition.modules.scope, Sight { resolver, site });
    if scope.nesting == Nesting::All {
        return nested(resolver, site, want, parts, chase);
    }
    // Where modules are in no other, only a function comes with everything of one.
    let comes = scope.nesting != Nesting::Nothing || (parts.len() == 1 && want.role == Role::Value);
    let opens = ImportMap::opening(site.units, site.from, &parts[0]);
    let opens = opens.filter(|one| comes && !chase.used.contains(one));
    let sources: Vec<Vec<String>> =
        opens.map(|open| source_of(resolver, site, open, chase.sources)).collect();
    // Of two that give it, neither is certain.
    let given: Vec<Qualified> =
        sources.iter().filter_map(|source| sight::one(sight, want, source, parts)).collect();
    let mut declared = given.iter().filter_map(|found| found.resolution.declaration());
    if let Ok(node) = declared.all_equal_value() {
        let one = given.into_iter().find(|found| found.resolution.declaration() == Some(node));
        let found = || Qualified::found(resolver.units, &resolver.table.partial, &[node]);
        return one.unwrap_or_else(found);
    }
    let ours = |source: &Vec<String>| sight.has(want, source);
    let hidden = scope.hides && !sources.iter().all(ours);
    let spaces = &site.units.namespaces[site.units.file_of(site.from) as usize];
    let separator = site.language.definition.modules.separator.as_str();
    for space in spaces.iter().rev() {
        let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
        let full = || [space.as_slice(), parts].concat();
        if let Some(found) = sight::one(sight, want, &space, parts) {
            return if hidden { Qualified::named(parts.to_vec()) } else { found };
        }
        if sight.is_space(&full()) {
            return Qualified::named(full());
        }
    }
    if hidden && parts.len() == 1 {
        Qualified::named(parts.to_vec())
    } else {
        sight::resolution(sight, want, &[], parts)
    }
}

/// What `open`, an import of everything written where `site` is, is of, by its qualified name,
/// as `sources` has it or finds it.
fn source_of<'a>(
    resolver: &Resolver<'a>,
    site: Site<'a>,
    open: Import<'a>,
    sources: &SourceMap<'a>,
) -> Vec<String> {
    let key = (site.units.file_of(site.from), open);
    if let Some(name) = sources.0.borrow().get(&key) {
        return name.clone();
    }
    let path = split(site, open.bound());
    // As written, for one that its own path leads through.
    sources.0.borrow_mut().insert(key, path.clone());
    let mut chase = Chase { used: vec![open], sources };
    let Qualified { path, .. } = lead(resolver, site.import(&open), Want::PATH, &path, &mut chase);
    sources.0.borrow_mut().insert(key, path.clone());
    path
}

/// What `parts`, wanted as `want`, is at `site`, from outside its file: of the namespaces around
/// it, the innermost first, or of what is imported, on `chase`.
fn nested<'a>(
    resolver: &Resolver<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &Chase<'_, 'a>,
) -> Qualified {
    let (space, sight) = (site.namespace(), Sight { resolver, site });
    let mut around = (0..=space.len()).rev().filter_map(|end| {
        let found = sight::right_in(sight, want, &space[..end], parts)?;
        Some((end, found))
    });
    let near = around.next();
    if let Some((end, found)) = &near
        && *end == space.len()
        && end > &0
    {
        return found.clone();
    }
    let file = resolver.units.root(site.units.file_of(site.from));
    let prelude = prelude(resolver, site);
    let opens = ImportMap::opening(site.units, site.from, &parts[0]).chain(prelude);
    let opens = opens
        .filter(|one| matches!(one.binds, Binding::Everything(_)) && !chase.used.contains(one));
    let (mut given, mut inner) = (Vec::new(), false);
    for open in opens {
        let source = source_of(resolver, site, open, chase.sources);
        // What is imported in a namespace comes before what is around that.
        let within = open.declaration;
        inner |= within != file && resolver.units.file_of(within) == site.units.file_of(site.from);
        given.extend(sight::right_in(sight, want, &source, parts));
    }
    let Some((_, near)) = near else {
        // Of two that give it, neither is certain; one that is in several files has one name.
        let one =
            given.iter().map(|found| (found.resolution.declaration(), &found.path)).all_equal();
        let first = given.into_iter().next().filter(|_| one);
        return first.unwrap_or_else(|| Qualified::named(parts.to_vec()));
    };
    let same =
        given.iter().all(|found| found.resolution.declaration() == near.resolution.declaration());
    if inner && !same { Qualified::named(parts.to_vec()) } else { near }
}

/// The imports that every file of the package `site` is in has, but its own.
fn prelude<'a>(resolver: &Resolver<'a>, site: Site) -> impl Iterator<Item = Import<'a>> {
    let file = site.units.file_of(site.from);
    let own = resolver.packages.of_file(file).map(Package::directory);
    resolver.table.prelude.of(own, file)
}

/// What `name` stands for in every file of the package `site` is in, in its parts.
fn given_to_all(resolver: &Resolver, site: Site, name: &str) -> Option<Vec<String>> {
    let is = |one: &Import| one.binds.name() == Some(name);
    prelude(resolver, site).find(is).map(|one| split(site, one.bound()))
}

/// The import right in `from` that gives `name`, as `resolver` has them.
fn gives<'a>(resolver: &Resolver<'a>, from: &Declaration, name: &str) -> Option<Import<'a>> {
    let given = resolver.table.imports.given(from.id, name);
    given.into_iter().find(|one| one.binds.name().is_some())
}

/// The parts of `path`, written at `site`, and what it picks out of where they lead.
fn split(site: Site, path: &lang::Name) -> Vec<String> {
    let imports = &site.language.definition.modules;
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
