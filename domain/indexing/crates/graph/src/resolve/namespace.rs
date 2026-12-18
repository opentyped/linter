//! Names where no file is a module: what is declared has one qualified name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use itertools::Itertools as _;
use lang::{DeclarationId, Given, Import, Inheritance, Kind, Outer, Path, Root};

use super::{
    Qualified, Resolution, Resolver, Role, Site, Supertypes, Want,
    sight::{self, Sight},
};
use crate::{
    Name,
    symbol::{Declaration, kept},
};

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(
    resolver: &Resolver,
    site: Site,
    want: Want,
    path: &Path,
) -> Option<(Name, Resolution)> {
    let parts = split(site, path);
    let first = parts.first()?;
    if want.role.space().is_some_and(|space| site.from.is_local(space, first, site.at)) {
        return None;
    }
    let mut found = lead(resolver, site, want, &parts, &mut Vec::new());
    if found.resolution.is_unknown() {
        let files = Sight { resolver, site }.files(want, &found.path);
        found.resolution = Resolution::files(files);
    }
    let text = found.path.join(&site.language.definition.imports.separator);
    let module_end = if want.role == Role::Path { text.len() } else { 0 };
    Some((Name { text, module_end }, found.resolution))
}

/// Where `parts`, wanted as `want`, leads from `site`; `used` are the imports that made it what
/// it is.
fn lead(
    resolver: &Resolver,
    site: Site,
    want: Want,
    parts: &[String],
    used: &mut Vec<usize>,
) -> Qualified {
    let (imports, sight) = (&site.language.definition.imports, Sight { resolver, site });
    let Some(first) = parts.first() else { return Qualified::named(Vec::new()) };
    match imports.roots.get(first) {
        Some(Root::Here) => return sight::resolution(sight, want, &site.module(), &parts[1..]),
        Some(Root::Package) => return sight::resolution(sight, want, &[], &parts[1..]),
        _ => {}
    }
    let mut unknown = false;
    for around in site.upward() {
        if let Some(found) = sight::right_inside(sight, want, around, parts) {
            return either(resolver, site, parts, found, used);
        }
        let given = gives(resolver, around, first);
        let itself = |one: &Import| want.role == Role::Path && split(site, one.bound()) == parts;
        let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
        if let Some(import) = given {
            used.push(kept(import));
            let path = [split(site, import.bound()).as_slice(), &parts[1..]].concat();
            return lead(resolver, site.import(import), want, &path, used);
        }
        let Some(found) = inherited(resolver, site, want, around, first) else { continue };
        if !found.resolution.is_unknown() {
            return either(resolver, site, parts, found.inside(&parts[1..]), used);
        }
        unknown = true;
    }
    if unknown {
        return Qualified::named(parts.to_vec());
    }
    if let Some(path) = given_to_all(resolver, site, first).filter(|path| path != parts) {
        return sight::resolution(sight, want, &[], &[&path, &parts[1..]].concat());
    }
    elsewhere(resolver, site, want, parts, used)
}

/// `found`, what `parts` are at `site`; unless that is a field called as its type, of which the
/// name may mean either: what is in an enum is of the type, and of others that is not known.
fn either(
    resolver: &Resolver,
    site: Site,
    parts: &[String],
    found: Qualified,
    used: &mut Vec<usize>,
) -> Qualified {
    let imports = &site.language.definition.imports;
    let files = resolver.files;
    let is = |id: DeclarationId| {
        let node = files.node(id);
        let kind = node.declaration.signature.returns.as_deref().map(|kind| imports.plain(kind));
        let kind = kind.map(|kind| kind.trim_end_matches('?'));
        let last = kind.and_then(|kind| kind.rsplit(imports.separator.as_str()).next());
        node.declaration.kind == Kind::Field
            && node.declaration.name == parts[0]
            && last == Some(&node.declaration.name)
    };
    if !imports.scope.types.either
        || parts.len() == 1
        || !found.resolution.declaration().is_some_and(is)
    {
        return found;
    }
    let of = lead(resolver, site, Want::of(Role::Type), &parts[..1], used).resolution.declaration();
    let of = of.filter(|of| files.node(*of).declaration.kind == Kind::Enum);
    match of.map_or(&[][..], |of| resolver.table.members.has(of, &parts[1])) {
        [] => Qualified::named(parts.to_vec()),
        members => {
            Qualified::found(resolver.files, &resolver.table.partial, members).inside(&parts[2..])
        }
    }
}

/// What `name`, written at `site` and wanted as `want`, is of what `of` inherits, when that is a
/// type.
fn inherited(
    resolver: &Resolver,
    site: Site,
    want: Want,
    of: Declaration,
    name: &str,
) -> Option<Qualified> {
    let inherits = site.language.definition.imports.scope.inherited != Inheritance::Nothing;
    if !inherits || want.role == Role::Path || !of.node.declaration.kind.is_type() {
        return None;
    }
    let look =
        |site: Site, want: Want, path: &Path| look(resolver, site, want, path)?.1.declaration();
    Supertypes::of(resolver, of.id(), &look).member(want, site.language, name)
}

/// What `parts`, written at `site` and wanted as `want`, is from outside its file: of what is
/// imported with everything of something, beside the file in its namespaces, or by its qualified
/// name.
fn elsewhere(
    resolver: &Resolver,
    site: Site,
    want: Want,
    parts: &[String],
    used: &[usize],
) -> Qualified {
    let (scope, sight) = (site.language.definition.imports.scope, Sight { resolver, site });
    if scope.around == Outer::All {
        return nested(resolver, site, want, parts, used);
    }
    // Where modules are in no other, only a function comes with everything of one.
    let comes = scope.around != Outer::Nothing || (parts.len() == 1 && want.role == Role::Value);
    let opens = site.from.opening(&parts[0]);
    let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
    let sources: Vec<Vec<String>> = opens.map(|open| source_of(resolver, site, open)).collect();
    // Of two that give it, neither is certain.
    let given: Vec<Qualified> =
        sources.iter().filter_map(|source| sight::one(sight, want, source, parts)).collect();
    let mut declared = given.iter().filter_map(|found| found.resolution.declaration());
    if let Ok(node) = declared.all_equal_value() {
        let one = given.into_iter().find(|found| found.resolution.declaration() == Some(node));
        let found = || Qualified::found(resolver.files, &resolver.table.partial, &[node]);
        return one.unwrap_or_else(found);
    }
    let ours = |source: &Vec<String>| sight.has(want, source);
    let hidden = scope.hides && !sources.iter().all(ours);
    let spaces = &site.from.names().namespaces;
    let separator = site.language.definition.imports.separator.as_str();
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

/// What `open`, an import of everything written where `site` is, is of, by its qualified name.
fn source_of(resolver: &Resolver, site: Site, open: &Import) -> Vec<String> {
    let file = site.from.node.file;
    if let Some(name) = resolver.sources.get(file, &kept(open)) {
        return name;
    }
    let path = split(site, open.bound());
    // As written, for one that its own path leads through.
    resolver.sources.keep(file, kept(open), path.clone());
    let at = site.import(open);
    let Qualified { path, .. } = lead(resolver, at, Want::PATH, &path, &mut vec![kept(open)]);
    resolver.sources.keep(file, kept(open), path.clone());
    path
}

/// What `parts`, wanted as `want`, is at `site`, from outside its file: of the namespaces around
/// it, the innermost first, or of what is imported; `used` are the imports that made it what it
/// is.
fn nested(
    resolver: &Resolver,
    site: Site,
    want: Want,
    parts: &[String],
    used: &[usize],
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
    let file = resolver.files.root(site.from.node.file);
    let prelude = prelude(resolver, site);
    let opens = site.from.opening(&parts[0]).chain(prelude);
    let opens =
        opens.filter(|one| matches!(one.gives, Given::Everything(_)) && !used.contains(&kept(one)));
    let (mut given, mut inner) = (Vec::new(), false);
    for open in opens {
        let source = source_of(resolver, site, open);
        // What is imported in a namespace comes before what is around that.
        let within = open.declaration;
        inner |= within != file && resolver.files.file_of(within) == site.from.node.file;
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
fn prelude<'a>(resolver: &Resolver<'a>, site: Site) -> impl Iterator<Item = &'a Import> {
    let path = &site.from.file().path;
    let around = resolver.packages.around(site.language, path);
    let own = around.first().map(|one| one.directory());
    resolver.table.prelude.of(own, site.from.node.file)
}

/// What `name` stands for in every file of the package `site` is in, in its parts.
fn given_to_all(resolver: &Resolver, site: Site, name: &str) -> Option<Vec<String>> {
    let is = |one: &&Import| one.name() == Some(name);
    prelude(resolver, site).find(is).map(|one| split(site, one.bound()))
}

/// The import right in `from` that gives `name`, as `resolver` has them.
fn gives<'a>(resolver: &Resolver<'a>, from: Declaration, name: &str) -> Option<&'a Import> {
    let given = resolver.table.imports.given(from.id(), name);
    given.into_iter().find(|one| one.name().is_some())
}

/// The parts of `path`, written at `site`, and what it picks out of where they lead.
fn split(site: Site, path: &Path) -> Vec<String> {
    let imports = &site.language.definition.imports;
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
