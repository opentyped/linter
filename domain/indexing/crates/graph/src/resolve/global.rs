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

use super::{
    Environment, Member, Resolution, Role, Site, Supertypes, Want,
    qualified::{self, View},
};
use crate::{Declaration, FileId, Name, Package, symbol::Import};

/// What each import of everything is of, by its qualified name, by the file that asks and the
/// import: found while one name is looked up.
#[derive(Default)]
struct SourceMap<'a>(RefCell<HashMap<(FileId, Import<'a>), Vec<String>>>);

/// One chase through imports: those it has followed, and what imports of everything are of.
struct Chase<'s, 'a> {
    used: Vec<Import<'a>>,
    sources: &'s SourceMap<'a>,
}

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
) -> Option<(Name, Resolution)> {
    let mut found = find(env, &SourceMap::default(), site, want, path)?;
    if found.resolution.is_unknown() {
        found.resolution = Resolution::files(View { env, site }.files(want, &found.path));
    }
    let text = found.path.join(&site.language.definition.modules.separator);
    let name = if want.role == Role::Path { Name::imported(text) } else { Name::new(&text) };
    Some((name, found.resolution))
}

/// What `path`, wanted as `want`, is at `site`, where `sources` says what imports of everything
/// are of; nothing when it is local.
fn find<'a>(
    env: &Environment<'a>,
    sources: &SourceMap<'a>,
    site: Site<'a>,
    want: Want,
    path: &lang::unit::Name,
) -> Option<qualified::Match> {
    let parts = split(site, path);
    let first = parts.first()?;
    if want.role.space().is_some_and(|space| site.units.is_local(site.from, space, first, site.at))
    {
        return None;
    }
    Some(lead(env, site, want, &parts, &mut Chase { used: Vec::new(), sources }))
}

/// Where `parts`, wanted as `want`, leads from `site`, on `chase`.
fn lead<'a>(
    env: &Environment<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &mut Chase<'_, 'a>,
) -> qualified::Match {
    let view = View { env, site };
    let Some((first, rest)) = parts.split_first() else {
        return qualified::Match::named(Vec::new());
    };
    anchored(view, want, first, rest)
        .or_else(|| within(view, want, parts, chase))
        .or_else(|| package_import(view, want, parts))
        .unwrap_or_else(|| elsewhere(env, site, want, parts, chase))
}

/// An explicit root bypasses lexical bindings.
fn anchored(view: View, want: Want, first: &str, rest: &[String]) -> Option<qualified::Match> {
    match view.site.language.definition.modules.roots.get(first)? {
        Anchor::Home => Some(view.resolution(want, &view.site.module(), rest)),
        Anchor::Package => Some(view.resolution(want, &[], rest)),
        Anchor::Parent => None,
    }
}

/// Search each scope before moving outward. Unknown inheritance blocks external fallback.
fn within<'a>(
    view: View<'_, 'a>,
    want: Want,
    parts: &[String],
    chase: &mut Chase<'_, 'a>,
) -> Option<qualified::Match> {
    let View { env, site } = view;
    let first = parts.first()?;
    let mut unknown = false;
    for around in site.upward() {
        if let Some(found) = view.right_inside(want, around, parts) {
            return Some(either(env, site, parts, found, chase));
        }
        if let Some(import) = gives(env, around, first)
            && let Some(found) = follow(view, want, parts, chase, import)
        {
            return Some(found);
        }
        let Some(found) = inherited(env, chase.sources, want, around, first) else { continue };
        if !found.resolution.is_unknown() {
            return Some(either(env, site, parts, found.inside(&parts[1..]), chase));
        }
        unknown = true;
    }
    unknown.then(|| qualified::Match::named(parts.to_vec()))
}

/// Resolve the remaining path at the import site, excluding cycles and the path itself.
fn follow<'a>(
    view: View<'_, 'a>,
    want: Want,
    parts: &[String],
    chase: &mut Chase<'_, 'a>,
    import: Import<'a>,
) -> Option<qualified::Match> {
    if chase.used.contains(&import) {
        return None;
    }
    let mut path = split(view.site, import.bound());
    if want.role == Role::Path && path == parts {
        return None;
    }
    chase.used.push(import);
    path.extend_from_slice(&parts[1..]);
    Some(lead(view.env, view.site.import(&import), want, &path, chase))
}

/// `found`, what `parts` are at `site`; unless that is a field called as its type, of which the
/// name may mean either: what is in an enum is of the type, and of others that is not known.
fn either<'a>(
    env: &Environment<'a>,
    site: Site<'a>,
    parts: &[String],
    found: qualified::Match,
    chase: &mut Chase<'_, 'a>,
) -> qualified::Match {
    let system = &site.language.definition.modules;
    let units = env.units;
    let is = |id: DeclarationId| {
        let node = units.declaration(id);
        let kind = node.syntax.signature.returns.as_deref().map(|kind| system.plain(kind));
        let kind = kind.map(|kind| kind.trim_end_matches('?'));
        let last = kind.and_then(|kind| kind.rsplit(system.separator.as_str()).next());
        node.syntax.kind == Kind::Field
            && node.syntax.name == parts[0]
            && last == Some(&node.syntax.name)
    };
    if !system.scope.types.either
        || parts.len() == 1
        || !found.resolution.declaration().is_some_and(is)
    {
        return found;
    }
    let of = lead(env, site, Want::of(Role::Type), &parts[..1], chase).resolution.declaration();
    let of = of.filter(|of| units.declaration(*of).syntax.kind == Kind::Enum);
    match of.map_or(&[][..], |of| env.table.members.has(of, &parts[1])) {
        [] => qualified::Match::named(parts.to_vec()),
        members => {
            qualified::Match::found(env.units, &env.table.partial, members).inside(&parts[2..])
        }
    }
}

/// What `name`, wanted as `want`, is of what `of` inherits, when that is a type; the types it
/// extends are looked up where `sources` says what imports of everything are of.
fn inherited<'a>(
    env: &Environment<'a>,
    sources: &SourceMap<'a>,
    want: Want,
    of: &Declaration,
    name: &str,
) -> Option<qualified::Match> {
    let language = env.units.file(of.id).language.as_deref()?;
    let inherits = language.definition.modules.scope.inheritance != Inheritance::Nothing;
    let types = inherits && want.role != Role::Path && of.syntax.kind.is_type();
    let look = |site: Site<'a>, want: Want, path: &lang::unit::Name| {
        find(env, sources, site, want, path)?.resolution.declaration()
    };
    let member = types.then(|| Supertypes::of(env, of.id, &look).member(want, language, name));
    Some(match member.flatten()? {
        Member::Declared(own) => qualified::Match::found(env.units, &env.table.partial, &own),
        Member::Unknown => qualified::Match::named(Vec::new()),
    })
}

/// What `parts`, written at `site` and wanted as `want`, is from outside its file: of what is
/// imported with everything of something, beside the file in its namespaces, or by its qualified
/// name.
fn elsewhere<'a>(
    env: &Environment<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &Chase<'_, 'a>,
) -> qualified::Match {
    let (scope, view) = (&site.language.definition.modules.scope, View { env, site });
    if scope.nesting == Nesting::All {
        return nested(env, site, want, parts, chase);
    }
    let sources = openings(view, want, parts, chase);
    if let Some(found) = imported(view, want, parts, &sources) {
        return found;
    }
    let hidden = scope.hides && sources.iter().any(|source| !view.has(want, source));
    nearby(view, want, parts, hidden)
}

/// Collect wildcard sources once. Even a source with no known match can hide a local name.
fn openings<'a>(
    view: View<'_, 'a>,
    want: Want,
    parts: &[String],
    chase: &Chase<'_, 'a>,
) -> Vec<Vec<String>> {
    let site = view.site;
    let nesting = site.language.definition.modules.scope.nesting;
    if nesting == Nesting::Nothing && (parts.len() != 1 || want.role != Role::Value) {
        return Vec::new();
    }
    Import::opening(site.units, site.from, &parts[0])
        .filter(|one| !chase.used.contains(one))
        .map(|open| source_of(view.env, site, open, chase.sources))
        .collect()
}

/// Several paths may name one declaration. Two distinct declarations are ambiguous.
fn imported(
    view: View,
    want: Want,
    parts: &[String],
    sources: &[Vec<String>],
) -> Option<qualified::Match> {
    let mut matches = sources.iter().filter_map(|source| {
        let found = view.one(want, source, parts)?;
        Some((found.resolution.declaration()?, found))
    });
    let (id, first) = matches.next()?;
    matches.all(|(other, _)| other == id).then_some(first)
}

/// Search enclosing namespaces from nearest to farthest before trying the absolute name.
fn nearby(view: View, want: Want, parts: &[String], hidden: bool) -> qualified::Match {
    let site = view.site;
    let spaces = &site.units.namespaces[site.units.file_of(site.from).index()];
    for space in spaces.iter().rev() {
        if let Some(found) = in_namespace(view, want, parts, space, hidden) {
            return found;
        }
    }
    if hidden && parts.len() == 1 {
        qualified::Match::named(parts.to_vec())
    } else {
        view.resolution(want, &[], parts)
    }
}

fn in_namespace(
    view: View,
    want: Want,
    parts: &[String],
    space: &str,
    hidden: bool,
) -> Option<qualified::Match> {
    let separator = view.site.language.definition.modules.separator.as_str();
    let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
    if let Some(found) = view.one(want, &space, parts) {
        return Some(if hidden { qualified::Match::named(parts.to_vec()) } else { found });
    }
    let full = [space.as_slice(), parts].concat();
    view.is_space(&full).then(|| qualified::Match::named(full))
}

/// What `open`, an import of everything written where `site` is, is of, by its qualified name,
/// as `sources` has it or finds it.
fn source_of<'a>(
    env: &Environment<'a>,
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
    let qualified::Match { path, .. } =
        lead(env, site.import(&open), Want::PATH, &path, &mut chase);
    sources.0.borrow_mut().insert(key, path.clone());
    path
}

/// What `parts`, wanted as `want`, is at `site`, from outside its file: of the namespaces around
/// it, the innermost first, or of what is imported, on `chase`.
fn nested<'a>(
    env: &Environment<'a>,
    site: Site<'a>,
    want: Want,
    parts: &[String],
    chase: &Chase<'_, 'a>,
) -> qualified::Match {
    let (space, view) = (site.namespace(), View { env, site });
    let mut around = (0..=space.len()).rev().filter_map(|end| {
        let found = view.right_in(want, &space[..end], parts)?;
        Some((end, found))
    });
    let near = around.next();
    if let Some((end, found)) = &near
        && *end == space.len()
        && end > &0
    {
        return found.clone();
    }
    let file = env.units.root(site.units.file_of(site.from));
    let prelude = prelude(env, site);
    let opens = Import::opening(site.units, site.from, &parts[0]).chain(prelude);
    let opens = opens
        .filter(|one| matches!(one.binds, Binding::Everything(_)) && !chase.used.contains(one));
    let (mut given, mut inner) = (Vec::new(), false);
    for open in opens {
        let source = source_of(env, site, open, chase.sources);
        // What is imported in a namespace comes before what is around that.
        let within = open.declaration;
        inner |= within != file && env.units.file_of(within) == site.units.file_of(site.from);
        given.extend(view.right_in(want, &source, parts));
    }
    let Some((_, near)) = near else {
        // Of two that give it, neither is certain; one that is in several files has one name.
        let one =
            given.iter().map(|found| (found.resolution.declaration(), &found.path)).all_equal();
        let first = given.into_iter().next().filter(|_| one);
        return first.unwrap_or_else(|| qualified::Match::named(parts.to_vec()));
    };
    let same =
        given.iter().all(|found| found.resolution.declaration() == near.resolution.declaration());
    if inner && !same { qualified::Match::named(parts.to_vec()) } else { near }
}

/// The imports that every file of the package `site` is in has, but its own.
fn prelude<'a>(env: &Environment<'a>, site: Site) -> impl Iterator<Item = Import<'a>> {
    let file = site.units.file_of(site.from);
    let own = env.borders.of_file(file).map(Package::directory);
    env.table.prelude.of(own, file)
}

/// Package-wide imports apply only after the enclosing scopes have no match.
fn package_import(view: View, want: Want, parts: &[String]) -> Option<qualified::Match> {
    let (first, rest) = parts.split_first()?;
    let import = prelude(view.env, view.site).find(|one| one.binds.name() == Some(first))?;
    let mut path = split(view.site, import.bound());
    if path == parts {
        return None;
    }
    path.extend_from_slice(rest);
    Some(view.resolution(want, &[], &path))
}

/// The import right in `from` that gives `name`, as `env` has them.
fn gives<'a>(env: &Environment<'a>, from: &Declaration, name: &str) -> Option<Import<'a>> {
    let given = env.table.imports.given(from.id, name);
    given.into_iter().find(|one| one.binds.name().is_some())
}

/// The parts of `path`, written at `site`, and what it picks out of where they lead.
fn split(site: Site, path: &lang::unit::Name) -> Vec<String> {
    let system = &site.language.definition.modules;
    let parts = system.split(&path.text, &system.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
