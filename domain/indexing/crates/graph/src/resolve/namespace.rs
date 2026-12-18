//! Names where no file is a module: what is declared has one qualified name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use lang::{Around, Binding, Gives, Inherited, Kind, Path, Root};

use super::{Lead, Resolution, Resolver, Role, Site, Supertypes, kept, only, sight};
use crate::{Name, symbol::Declaration};

/// What `path` is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(resolver: &Resolver, site: Site, path: &Path) -> Option<(Name, Lead)> {
    let parts = split(site, path);
    let first = parts.first()?;
    if site.role.space().is_some_and(|space| site.from.is_local(space, first, site.at)) {
        return None;
    }
    let mut found = lead(resolver, site, &parts, &mut Vec::new());
    if found.lead.is_unknown() {
        found.lead = Lead::files(sight::files(resolver, site, &found.path));
    }
    let text = found.path.join(&site.language.imports().separator);
    let module = if site.role == Role::Path { text.len() } else { 0 };
    Some((Name { text, module }, found.lead))
}

/// Where `parts` leads from `site`; `used` are the imports that made it what it is.
fn lead(resolver: &Resolver, site: Site, parts: &[String], used: &mut Vec<usize>) -> Resolution {
    let imports = site.language.imports();
    let Some(first) = parts.first() else { return Resolution::named(Vec::new()) };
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
        let itself = |one: &Binding| site.role == Role::Path && split(site, &one.path) == parts;
        let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
        if let Some(binding) = given {
            used.push(kept(binding));
            let path = [split(site, &binding.path).as_slice(), &parts[1..]].concat();
            return lead(resolver, site.of(binding), &path, used);
        }
        let Some(found) = inherited(resolver, site, around, first) else { continue };
        if !found.lead.is_unknown() {
            return either(resolver, site, parts, found.inside(&parts[1..]), used);
        }
        unknown = true;
    }
    if unknown {
        return Resolution::named(parts.to_vec());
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
    found: Resolution,
    used: &mut Vec<usize>,
) -> Resolution {
    let imports = site.language.imports();
    let nodes = &resolver.files.nodes;
    let is = |id: &u32| {
        let node = &nodes[*id as usize];
        let kind = node.signature.kind.as_deref().map(|kind| imports.plain(kind));
        let kind = kind.map(|kind| kind.trim_end_matches('?'));
        let last = kind.and_then(|kind| kind.rsplit(imports.separator.as_str()).next());
        node.kind == Kind::Field && node.name == parts[0] && last == Some(&node.name)
    };
    if !imports.scope.types.either
        || parts.len() == 1
        || !found.lead.declaration().is_some_and(|id| is(&id.into()))
    {
        return found;
    }
    let site = Site { role: Role::Type, arity: None, ..site };
    let of = lead(resolver, site, &parts[..1], used).lead.declaration().map(u32::from);
    let of = of.filter(|of| nodes[*of as usize].kind == Kind::Enum);
    match of.map_or(&[][..], |of| resolver.table.members.has(of, &parts[1])) {
        [] => Resolution::named(parts.to_vec()),
        members => {
            Resolution::found(resolver.files, &resolver.table.partial, members).inside(&parts[2..])
        }
    }
}

/// What `name`, written at `site`, is of what `of` inherits, when that is a type.
fn inherited(resolver: &Resolver, site: Site, of: Declaration, name: &str) -> Option<Resolution> {
    let inherits = site.language.imports().scope.inherited != Inherited::Nothing;
    if !inherits || site.role == Role::Path || !of.node.kind.is_type() {
        return None;
    }
    let look = |site: Site, path: &Path| {
        let found = look(resolver, site, path)?.1;
        found.declaration().map(u32::from)
    };
    Supertypes::of(resolver, of.node.id, &look).member(site, name)
}

/// What `parts`, written at `site`, is from outside its file: of what is imported with everything
/// of something, beside the file in its namespaces, or by its qualified name.
fn elsewhere(resolver: &Resolver, site: Site, parts: &[String], used: &[usize]) -> Resolution {
    let scope = site.language.imports().scope;
    if scope.around == Around::All {
        return nested(resolver, site, parts, used);
    }
    // Where modules are in no other, only a function comes with everything of one.
    let comes = scope.around != Around::Nothing || (parts.len() == 1 && site.role == Role::Value);
    let opens = site.from.opening(&parts[0]);
    let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
    let sources: Vec<Vec<String>> = opens.map(|open| source_of(resolver, site, open)).collect();
    // Of two that give it, neither is certain.
    let given: Vec<Resolution> =
        sources.iter().filter_map(|source| sight::one(resolver, site, source, parts)).collect();
    let declared = given.iter().filter_map(|found| found.lead.declaration());
    if let Some(node) = only(declared.map(u32::from)) {
        let one = given.into_iter().find(|found| found.lead.declaration() == Some(node.into()));
        let found = || Resolution::found(resolver.files, &resolver.table.partial, &[node]);
        return one.unwrap_or_else(found);
    }
    let ours = |source: &Vec<String>| sight::has(resolver, site, source);
    let hidden = scope.hides && !sources.iter().all(ours);
    let spaces = &site.from.names().spaces;
    let separator = site.language.imports().separator.as_str();
    for space in spaces.iter().rev() {
        let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
        let full = || [space.as_slice(), parts].concat();
        if let Some(found) = sight::one(resolver, site, &space, parts) {
            return if hidden { Resolution::named(parts.to_vec()) } else { found };
        }
        if sight::is_space(resolver, site, &full()) {
            return Resolution::named(full());
        }
    }
    if hidden && parts.len() == 1 {
        Resolution::named(parts.to_vec())
    } else {
        sight::resolution(resolver, site, &[], parts)
    }
}

/// What `open`, an import of everything written where `site` is, is of, by its qualified name.
fn source_of(resolver: &Resolver, site: Site, open: &Binding) -> Vec<String> {
    let file = site.from.node.file;
    if let Some(name) = resolver.sources.get(file, &kept(open)) {
        return name;
    }
    let path = split(site, &open.path);
    // As written, for one that its own path leads through.
    resolver.sources.keep(file, kept(open), path.clone());
    let at = site.import(open);
    let Resolution { path, .. } = lead(resolver, at, &path, &mut vec![kept(open)]);
    resolver.sources.keep(file, kept(open), path.clone());
    path
}

/// What `parts` is at `site`, from outside its file: of the namespaces around it, the innermost
/// first, or of what is imported; `used` are the imports that made it what it is.
fn nested(resolver: &Resolver, site: Site, parts: &[String], used: &[usize]) -> Resolution {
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
    let file = site.from.file().nodes.start;
    let prelude = prelude(resolver, site);
    let opens = site.from.opening(&parts[0]).chain(prelude);
    let opens = opens.filter(|one| matches!(one.gives, Gives::All) && !used.contains(&kept(one)));
    let (mut given, mut inner) = (Vec::new(), false);
    for open in opens {
        let source = source_of(resolver, site, open);
        // What is imported in a namespace comes before what is around that.
        inner |= open.within != file && resolver.files.file_of(open.within) == site.from.node.file;
        given.extend(sight::right_in(resolver, site, &source, parts));
    }
    let Some((_, near)) = near else {
        // Of two that give it, neither is certain; one that is in several files has one name.
        let mut given = given.into_iter();
        let Some(first) = given.next() else { return Resolution::named(parts.to_vec()) };
        let same = |other: Resolution| {
            (other.lead.declaration(), other.path) == (first.lead.declaration(), first.path.clone())
        };
        return if given.all(same) { first } else { Resolution::named(parts.to_vec()) };
    };
    let same = given.iter().all(|found| found.lead.declaration() == near.lead.declaration());
    if inner && !same { Resolution::named(parts.to_vec()) } else { near }
}

/// The imports that every file of the package `site` is in has, but its own.
fn prelude<'a>(resolver: &Resolver<'a>, site: Site) -> impl Iterator<Item = &'a Binding> {
    let path = &site.from.file().path;
    let around = resolver.packages.around(site.language, path);
    let own = around.first().map(|one| one.directory());
    resolver.table.prelude.of(own, site.from.node.file)
}

/// What `name` stands for in every file of the package `site` is in, in its parts.
fn given_to_all(resolver: &Resolver, site: Site, name: &str) -> Option<Vec<String>> {
    let is = |one: &&Binding| matches!(&one.gives, Gives::Name(own) if own == name);
    prelude(resolver, site).find(is).map(|one| split(site, &one.path))
}

/// The import right in `from` that gives `name`, as `resolver` has them.
fn gives<'a>(resolver: &Resolver<'a>, from: Declaration, name: &str) -> Option<&'a Binding> {
    let given = resolver.table.imports.given(from.node.id, name);
    given.into_iter().find(|one| matches!(one.gives, Gives::Name(_)))
}

/// The parts of `path`, written at `site`, and what it picks out of where they lead.
fn split(site: Site, path: &Path) -> Vec<String> {
    let imports = site.language.imports();
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
