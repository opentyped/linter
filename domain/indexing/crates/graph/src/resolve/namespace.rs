//! Names where no file is a module: what is declared has one qualified name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use itertools::Itertools as _;
use lang::{Binding as Import, Gives, Inheritance, Kind, Outer, Path, Root};

use super::{Qualified, Resolution, Resolver, Role, Site, Supertypes, sight};
use crate::{
    Name,
    symbol::{Declaration, Id, kept},
};

/// What `path` is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(resolver: &Resolver, site: Site, path: &Path) -> Option<(Name, Resolution)> {
    let parts = split(site, path);
    let first = parts.first()?;
    if site.role.space().is_some_and(|space| site.from.is_local(space, first, site.at)) {
        return None;
    }
    let mut found = lead(resolver, site, &parts, &mut Vec::new());
    if found.resolution.is_unknown() {
        found.resolution = Resolution::files(sight::files(resolver, site, &found.path));
    }
    let text = found.path.join(&site.language.definition.imports.separator);
    let module_end = if site.role == Role::Path { text.len() } else { 0 };
    Some((Name { text, module_end }, found.resolution))
}

/// Where `parts` leads from `site`; `used` are the imports that made it what it is.
fn lead(resolver: &Resolver, site: Site, parts: &[String], used: &mut Vec<usize>) -> Qualified {
    let imports = &site.language.definition.imports;
    let Some(first) = parts.first() else { return Qualified::named(Vec::new()) };
    match imports.roots.get(first) {
        Some(Root::Here) => {
            return sight::resolution(resolver, site, &site.module(), &parts[1..]);
        }
        Some(Root::Package) => return sight::resolution(resolver, site, &[], &parts[1..]),
        _ => {}
    }
    let mut unknown = false;
    for around in site.upward() {
        if let Some(found) = sight::right_inside(resolver, site, around, parts) {
            return either(resolver, site, parts, found, used);
        }
        let given = gives(resolver, around, first);
        let itself = |one: &Import| site.role == Role::Path && split(site, &one.path) == parts;
        let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
        if let Some(import) = given {
            used.push(kept(import));
            let path = [split(site, &import.path).as_slice(), &parts[1..]].concat();
            return lead(resolver, site.of(import), &path, used);
        }
        let Some(found) = inherited(resolver, site, around, first) else { continue };
        if !found.resolution.is_unknown() {
            return either(resolver, site, parts, found.inside(&parts[1..]), used);
        }
        unknown = true;
    }
    if unknown {
        return Qualified::named(parts.to_vec());
    }
    if let Some(path) = given_to_all(resolver, site, first).filter(|path| path != parts) {
        return sight::resolution(resolver, site, &[], &[&path, &parts[1..]].concat());
    }
    elsewhere(resolver, site, parts, used)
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
    let is = |id: Id| {
        let node = files.node(id);
        let kind = node.declaration.signature.kind.as_deref().map(|kind| imports.plain(kind));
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
    let site = Site { role: Role::Type, arity: None, ..site };
    let of = lead(resolver, site, &parts[..1], used).resolution.declaration();
    let of = of.filter(|of| files.node(*of).declaration.kind == Kind::Enum);
    match of.map_or(&[][..], |of| resolver.table.members.has(of, &parts[1])) {
        [] => Qualified::named(parts.to_vec()),
        members => {
            Qualified::found(resolver.files, &resolver.table.partial, members).inside(&parts[2..])
        }
    }
}

/// What `name`, written at `site`, is of what `of` inherits, when that is a type.
fn inherited(resolver: &Resolver, site: Site, of: Declaration, name: &str) -> Option<Qualified> {
    let inherits = site.language.definition.imports.scope.inherited != Inheritance::Nothing;
    if !inherits || site.role == Role::Path || !of.node.declaration.kind.is_type() {
        return None;
    }
    let look = |site: Site, path: &Path| look(resolver, site, path)?.1.declaration();
    Supertypes::of(resolver, of.id(), &look).member(site, name)
}

/// What `parts`, written at `site`, is from outside its file: of what is imported with everything
/// of something, beside the file in its namespaces, or by its qualified name.
fn elsewhere(resolver: &Resolver, site: Site, parts: &[String], used: &[usize]) -> Qualified {
    let scope = site.language.definition.imports.scope;
    if scope.around == Outer::All {
        return nested(resolver, site, parts, used);
    }
    // Where modules are in no other, only a function comes with everything of one.
    let comes = scope.around != Outer::Nothing || (parts.len() == 1 && site.role == Role::Value);
    let opens = site.from.opening(&parts[0]);
    let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
    let sources: Vec<Vec<String>> = opens.map(|open| source_of(resolver, site, open)).collect();
    // Of two that give it, neither is certain.
    let given: Vec<Qualified> =
        sources.iter().filter_map(|source| sight::one(resolver, site, source, parts)).collect();
    let mut declared = given.iter().filter_map(|found| found.resolution.declaration());
    if let Ok(node) = declared.all_equal_value() {
        let one = given.into_iter().find(|found| found.resolution.declaration() == Some(node));
        let found = || Qualified::found(resolver.files, &resolver.table.partial, &[node]);
        return one.unwrap_or_else(found);
    }
    let ours = |source: &Vec<String>| sight::has(resolver, site, source);
    let hidden = scope.hides && !sources.iter().all(ours);
    let spaces = &site.from.names().spaces;
    let separator = site.language.definition.imports.separator.as_str();
    for space in spaces.iter().rev() {
        let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
        let full = || [space.as_slice(), parts].concat();
        if let Some(found) = sight::one(resolver, site, &space, parts) {
            return if hidden { Qualified::named(parts.to_vec()) } else { found };
        }
        if sight::is_space(resolver, site, &full()) {
            return Qualified::named(full());
        }
    }
    if hidden && parts.len() == 1 {
        Qualified::named(parts.to_vec())
    } else {
        sight::resolution(resolver, site, &[], parts)
    }
}

/// What `open`, an import of everything written where `site` is, is of, by its qualified name.
fn source_of(resolver: &Resolver, site: Site, open: &Import) -> Vec<String> {
    let file = site.from.node.file;
    if let Some(name) = resolver.sources.get(file, &kept(open)) {
        return name;
    }
    let path = split(site, &open.path);
    // As written, for one that its own path leads through.
    resolver.sources.keep(file, kept(open), path.clone());
    let at = site.import(open);
    let Qualified { path, .. } = lead(resolver, at, &path, &mut vec![kept(open)]);
    resolver.sources.keep(file, kept(open), path.clone());
    path
}

/// What `parts` is at `site`, from outside its file: of the namespaces around it, the innermost
/// first, or of what is imported; `used` are the imports that made it what it is.
fn nested(resolver: &Resolver, site: Site, parts: &[String], used: &[usize]) -> Qualified {
    let space = site.namespace();
    let mut around = (0..=space.len()).rev().filter_map(|end| {
        let found = sight::right_in(resolver, site, &space[..end], parts)?;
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
    let opens = opens.filter(|one| matches!(one.gives, Gives::All) && !used.contains(&kept(one)));
    let (mut given, mut inner) = (Vec::new(), false);
    for open in opens {
        let source = source_of(resolver, site, open);
        // What is imported in a namespace comes before what is around that.
        let within = Id::from(open.within);
        inner |= within != file && resolver.files.file_of(within) == site.from.node.file;
        given.extend(sight::right_in(resolver, site, &source, parts));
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
    let is = |one: &&Import| matches!(&one.gives, Gives::Name(own) if own == name);
    prelude(resolver, site).find(is).map(|one| split(site, &one.path))
}

/// The import right in `from` that gives `name`, as `resolver` has them.
fn gives<'a>(resolver: &Resolver<'a>, from: Declaration, name: &str) -> Option<&'a Import> {
    let given = resolver.table.imports.given(from.id(), name);
    given.into_iter().find(|one| matches!(one.gives, Gives::Name(_)))
}

/// The parts of `path`, written at `site`, and what it picks out of where they lead.
fn split(site: Site, path: &Path) -> Vec<String> {
    let imports = &site.language.definition.imports;
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
