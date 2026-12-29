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
    let view = View { env, site };
    let mut found = SourceMap::default().find(view, want, path)?;
    if found.resolution.is_unknown() {
        found.resolution = Resolution::files(view.files(want, &found.path));
    }
    let text = found.path.join(&site.language.definition.modules.separator);
    let name = if want.role == Role::Path { Name::imported(text) } else { Name::new(&text) };
    Some((name, found.resolution))
}

/// One name in one lexical context. Following an import starts a new lookup
/// but keeps the same chain of visited imports.
struct GlobalLookup<'r, 'a> {
    view: View<'r, 'a>,
    want: Want,
    parts: &'r [String],
}

impl<'a> GlobalLookup<'_, 'a> {
    fn lead(&self, chase: &mut Chase<'_, 'a>) -> qualified::Match {
        let Some((first, rest)) = self.parts.split_first() else {
            return qualified::Match::named(Vec::new());
        };
        self.anchored(first, rest)
            .or_else(|| self.within(chase))
            .or_else(|| package_import(self.view, self.want, self.parts))
            .unwrap_or_else(|| self.elsewhere(chase))
    }

    /// An explicit root bypasses lexical bindings.
    fn anchored(&self, first: &str, rest: &[String]) -> Option<qualified::Match> {
        let site = self.view.site;
        match site.language.definition.modules.roots.get(first)? {
            Anchor::Home => Some(self.view.resolution(self.want, &site.module(), rest)),
            Anchor::Package => Some(self.view.resolution(self.want, &[], rest)),
            Anchor::Parent => None,
        }
    }

    /// Search each scope before moving outward. Unknown inheritance blocks external fallback.
    fn within(&self, chase: &mut Chase<'_, 'a>) -> Option<qualified::Match> {
        let mut unknown = false;
        for around in self.view.site.upward() {
            if let Some(found) = self.declared(chase, around) {
                return Some(found);
            }
            let Some(found) = self.inherited(chase.sources, around) else { continue };
            if !found.resolution.is_unknown() {
                return Some(self.either(found.inside(&self.parts[1..]), chase));
            }
            unknown = true;
        }
        unknown.then(|| qualified::Match::named(self.parts.to_vec()))
    }

    /// Local declarations take priority over imports in the same scope.
    fn declared(
        &self,
        chase: &mut Chase<'_, 'a>,
        around: &Declaration,
    ) -> Option<qualified::Match> {
        if let Some(found) = self.view.right_inside(self.want, around, self.parts) {
            return Some(self.either(found, chase));
        }
        let import = gives(self.view.env, around, self.parts.first()?)?;
        chase.follow(self, import)
    }

    /// A field can share its name with its type. Only an enum member resolves
    /// that ambiguity in favor of the type.
    fn either(&self, found: qualified::Match, chase: &mut Chase<'_, 'a>) -> qualified::Match {
        let View { env, site } = self.view;
        let parts = self.parts;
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
        let ty = GlobalLookup { view: self.view, want: Want::of(Role::Type), parts: &parts[..1] };
        let of = ty.lead(chase).resolution.declaration();
        let of = of.filter(|of| units.declaration(*of).syntax.kind == Kind::Enum);
        match of.map_or(&[][..], |of| env.table.members.has(of, &parts[1])) {
            [] => qualified::Match::named(parts.to_vec()),
            members => {
                qualified::Match::found(env.units, &env.table.partial, members).inside(&parts[2..])
            }
        }
    }

    /// Look up the supertypes at their own declaration sites.
    fn inherited(&self, sources: &SourceMap<'a>, of: &Declaration) -> Option<qualified::Match> {
        let (env, want) = (self.view.env, self.want);
        let language = env.units.file(of.id).language.as_deref()?;
        let inherits = language.definition.modules.scope.inheritance != Inheritance::Nothing;
        if !inherits || want.role == Role::Path || !of.syntax.kind.is_type() {
            return None;
        }
        let look = |site: Site<'a>, want: Want, path: &lang::unit::Name| {
            sources.find(View { env, site }, want, path)?.resolution.declaration()
        };
        let types = Supertypes::of(env, of.id, &look);
        Some(match types.member(want, language, &self.parts[0])? {
            Member::Declared(own) => qualified::Match::found(env.units, &env.table.partial, &own),
            Member::Unknown => qualified::Match::named(Vec::new()),
        })
    }

    /// Wildcard imports precede nearby namespaces and the absolute name.
    fn elsewhere(&self, chase: &Chase<'_, 'a>) -> qualified::Match {
        let scope = &self.view.site.language.definition.modules.scope;
        if scope.nesting == Nesting::All {
            return self.nested(chase);
        }
        let sources = self.openings(chase);
        self.imported(&sources).unwrap_or_else(|| {
            let hidden =
                scope.hides && sources.iter().any(|source| !self.view.has(self.want, source));
            self.nearby(hidden)
        })
    }

    /// Even a wildcard source with no known match can hide a local name.
    fn openings(&self, chase: &Chase<'_, 'a>) -> Vec<Vec<String>> {
        let site = self.view.site;
        let nesting = site.language.definition.modules.scope.nesting;
        if nesting == Nesting::Nothing && (self.parts.len() != 1 || self.want.role != Role::Value) {
            return Vec::new();
        }
        Import::opening(site.units, site.from, &self.parts[0])
            .filter(|one| !chase.used.contains(one))
            .map(|open| chase.sources.source(self.view, open))
            .collect()
    }

    /// Several paths may name one declaration. Two distinct declarations are ambiguous.
    fn imported(&self, sources: &[Vec<String>]) -> Option<qualified::Match> {
        let mut matches = sources.iter().filter_map(|source| {
            let found = self.view.one(self.want, source, self.parts)?;
            Some((found.resolution.declaration()?, found))
        });
        let (id, first) = matches.next()?;
        matches.all(|(other, _)| other == id).then_some(first)
    }

    /// Search enclosing namespaces from nearest to farthest before trying the absolute name.
    fn nearby(&self, hidden: bool) -> qualified::Match {
        let site = self.view.site;
        let spaces = &site.units.namespaces[site.units.file_of(site.from).index()];
        let near = spaces.iter().rev().find_map(|space| self.in_namespace(space, hidden));
        near.unwrap_or_else(|| {
            if hidden && self.parts.len() == 1 {
                qualified::Match::named(self.parts.to_vec())
            } else {
                self.view.resolution(self.want, &[], self.parts)
            }
        })
    }

    fn in_namespace(&self, space: &str, hidden: bool) -> Option<qualified::Match> {
        let Self { view, want, parts } = *self;
        let separator = view.site.language.definition.modules.separator.as_str();
        let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
        if let Some(found) = view.one(want, &space, parts) {
            return Some(if hidden { qualified::Match::named(parts.to_vec()) } else { found });
        }
        let full = [space.as_slice(), parts].concat();
        view.is_space(&full).then(|| qualified::Match::named(full))
    }

    /// An exact namespace match takes precedence over imports from outer namespaces.
    fn nested(&self, chase: &Chase<'_, 'a>) -> qualified::Match {
        let Self { view, want, parts } = *self;
        let space = view.site.namespace();
        let near = (0..=space.len()).rev().find_map(|end| {
            let found = view.right_in(want, &space[..end], parts)?;
            Some((end, found))
        });
        match near {
            Some((end, found)) if end == space.len() && end > 0 => found,
            other => chase.wildcards(self).choose(other.map(|(_, found)| found), parts),
        }
    }
}

/// A wildcard in an inner namespace can hide a declaration farther out.
struct Wildcards {
    given: Vec<qualified::Match>,
    inner: bool,
}

impl<'a> Chase<'_, 'a> {
    /// Resolve the remaining path at the import site, excluding cycles and the path itself.
    fn follow(
        &mut self,
        lookup: &GlobalLookup<'_, 'a>,
        import: Import<'a>,
    ) -> Option<qualified::Match> {
        if self.used.contains(&import) {
            return None;
        }
        let mut path = split(lookup.view.site, import.bound());
        if lookup.want.role == Role::Path && path == lookup.parts {
            return None;
        }
        self.used.push(import);
        path.extend_from_slice(&lookup.parts[1..]);
        let view = View { site: lookup.view.site.import(&import), ..lookup.view };
        Some(GlobalLookup { view, want: lookup.want, parts: &path }.lead(self))
    }

    fn wildcards(&self, lookup: &GlobalLookup<'_, 'a>) -> Wildcards {
        let View { env, site } = lookup.view;
        let file = site.units.file_of(site.from);
        let root = env.units.root(file);
        let opens =
            Import::opening(site.units, site.from, &lookup.parts[0]).chain(prelude(env, site));
        let opens = opens
            .filter(|one| matches!(one.binds, Binding::Everything(_)) && !self.used.contains(one));
        let (mut given, mut inner) = (Vec::new(), false);
        for open in opens {
            let source = self.sources.source(lookup.view, open);
            inner |= open.declaration != root && env.units.file_of(open.declaration) == file;
            given.extend(lookup.view.right_in(lookup.want, &source, lookup.parts));
        }
        Wildcards { given, inner }
    }
}

impl<'a> SourceMap<'a> {
    /// Inherited lookups share the import cache but start their own chase.
    fn find(
        &self,
        view: View<'_, 'a>,
        want: Want,
        path: &lang::unit::Name,
    ) -> Option<qualified::Match> {
        let site = view.site;
        let parts = split(site, path);
        let first = parts.first()?;
        let local = |space| site.units.is_local(site.from, space, first, site.at);
        if want.role.space().is_some_and(local) {
            return None;
        }
        let lookup = GlobalLookup { view, want, parts: &parts };
        Some(lookup.lead(&mut Chase { used: Vec::new(), sources: self }))
    }

    /// Cache the written path before following it so a recursive import terminates.
    fn source(&self, view: View<'_, 'a>, open: Import<'a>) -> Vec<String> {
        let key = (view.site.units.file_of(view.site.from), open);
        if let Some(name) = self.0.borrow().get(&key) {
            return name.clone();
        }
        let parts = split(view.site, open.bound());
        self.0.borrow_mut().insert(key, parts.clone());
        let mut chase = Chase { used: vec![open], sources: self };
        let view = View { site: view.site.import(&open), ..view };
        let path = GlobalLookup { view, want: Want::PATH, parts: &parts }.lead(&mut chase).path;
        self.0.borrow_mut().insert(key, path.clone());
        path
    }
}

impl Wildcards {
    fn choose(self, near: Option<qualified::Match>, parts: &[String]) -> qualified::Match {
        let Self { given, inner } = self;
        let Some(near) = near else {
            // Of two that give it, neither is certain; one that is in several files has one name.
            let one =
                given.iter().map(|found| (found.resolution.declaration(), &found.path)).all_equal();
            let first = given.into_iter().next().filter(|_| one);
            return first.unwrap_or_else(|| qualified::Match::named(parts.to_vec()));
        };
        let same = given
            .iter()
            .all(|found| found.resolution.declaration() == near.resolution.declaration());
        if inner && !same { qualified::Match::named(parts.to_vec()) } else { near }
    }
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
