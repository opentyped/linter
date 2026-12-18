//! What is declared by its qualified name, as far as it can be seen from where a name is written.

use lang::{DeclarationId, Outer};

use super::{Qualified, Resolution, Resolver, Role, Site};
use crate::symbol::{Declaration, Namespace};

/// Whether code where `site` is sees what is in the file `file`.
fn sees(resolver: &Resolver, site: Site, file: u32) -> bool {
    resolver.borders.sees(site.from.node.file, file)
}

/// Every declaration that `name` is the qualified name of, that `site` sees, and that can be what
/// is named as `wanted` says.
fn named(resolver: &Resolver, site: Site, wanted: Site, name: &[String]) -> Vec<DeclarationId> {
    let (files, table) = (resolver.files, &resolver.table);
    let mut named = table.qualified.named(wanted.language, name);
    named.retain(|node| {
        let node = files.node(*node);
        sees(resolver, site, node.file) && wanted.fits(node, &table.arity)
    });
    named
}

/// Whether `name` is a namespace some file `site` sees is in, or one around that.
pub(crate) fn is_space(resolver: &Resolver, site: Site, name: &[String]) -> bool {
    let space = resolver.table.namespaces.get(site.language, name);
    space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| sees(resolver, site, *file)))
}

/// Whether `name` is a namespace, or something declared, that `site` sees.
pub(crate) fn has(resolver: &Resolver, site: Site, name: &[String]) -> bool {
    is_space(resolver, site, name) || !named(resolver, site, site.around(), name).is_empty()
}

/// The files `site` sees that declare what is called `name`, or are in the namespace: those in
/// any inside it, when none is right in it.
pub(crate) fn files(resolver: &Resolver, site: Site, name: &[String]) -> Vec<u32> {
    let visible = |files: &[u32]| -> Vec<u32> {
        files.iter().copied().filter(|file| sees(resolver, site, *file)).collect()
    };
    let space = resolver.table.namespaces.get(site.language, name);
    let mut files = space.map_or_else(Vec::new, |Namespace { own, inside }| {
        let own = visible(own);
        if own.is_empty() { visible(inside) } else { own }
    });
    let named = named(resolver, site, site, name);
    files.extend(named.into_iter().map(|node| resolver.files.file_of(node)));
    files.sort_unstable();
    files.dedup();
    files
}

/// What `parts` is, written at `site`, when `around`, in the same file, declares the first of
/// them: that, or something of it that is not known.
pub(crate) fn right_inside(
    resolver: &Resolver,
    site: Site,
    around: Declaration,
    parts: &[String],
) -> Option<Qualified> {
    let id = around.id();
    let of = resolver.table.partial.of(&id);
    let is = |node: &&DeclarationId| {
        let inner = Declaration::of(resolver.files, **node);
        match around.node.declaration.parent {
            None => inner.node.file == around.node.file,
            Some(_) => inner.upward().any(|it| of.contains(&it.id())),
        }
    };
    longest(resolver, site, &around.name(), parts, |_, nodes| {
        Some(nodes.iter().filter(is).copied().collect())
    })
}

/// The same as [`one`], or that it is not known.
pub(crate) fn resolution(
    resolver: &Resolver,
    site: Site,
    base: &[String],
    parts: &[String],
) -> Qualified {
    one(resolver, site, base, parts).unwrap_or_else(|| Qualified::named([base, parts].concat()))
}

/// What `parts` is in `base`, written at `site`, whichever file that is in. Of what is declared
/// several times, only its name is certain; and so is it of what is in a namespace that does not
/// declare it.
pub(crate) fn one(
    resolver: &Resolver,
    site: Site,
    base: &[String],
    parts: &[String],
) -> Option<Qualified> {
    let (files, partial) = (resolver.files, &resolver.table.partial);
    longest(resolver, site, base, parts, |name, nodes| {
        let is_one = Resolution::declared(files, partial, nodes).declaration().is_some();
        (is_one || nodes.is_empty() && !is_space(resolver, site, name)).then(|| nodes.to_vec())
    })
}

/// What `parts` is in `space`, written at `site`, when that has the first of them: more than one
/// file may, and then only its name is certain.
pub(crate) fn right_in(
    resolver: &Resolver,
    site: Site,
    space: &[String],
    parts: &[String],
) -> Option<Qualified> {
    let first = [space, &parts[..1]].concat();
    let has = match parts.len() {
        // Only the last of them is what is meant.
        1 => is_space(resolver, site, &first) || !named(resolver, site, site, &first).is_empty(),
        _ => has(resolver, site, &first),
    };
    has.then(|| resolution(resolver, site, space, parts))
}

/// What the longest start of `parts` in `base`, written at `site`, is, of the declarations `of`
/// leaves of those with that name; where it leaves nothing to look for, nothing shorter is meant
/// either. What is left over is a member of it: its code may not declare it, when a macro or what
/// it extends does.
fn longest(
    resolver: &Resolver,
    site: Site,
    base: &[String],
    parts: &[String],
    of: impl Fn(&[String], &[DeclarationId]) -> Option<Vec<DeclarationId>>,
) -> Option<Qualified> {
    let (files, partial) = (resolver.files, &resolver.table.partial);
    // Where modules are in no other, a longer name is another module: only a last member
    // may be left.
    let flat = site.language.definition.imports.scope.around == Outer::Nothing;
    let value = site.role == Role::Value;
    let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
    (least..=parts.len()).rev().find_map(|used| {
        let name = [base, &parts[..used]].concat();
        let left = used < parts.len();
        let named = named(resolver, site, if left { site.around() } else { site }, &name);
        let Some(nodes) = of(&name, &named) else {
            let found = Qualified::named([base, parts].concat());
            // One of these it is; but what a namespace does not declare here may be another's.
            let lead = Resolution::among(files, partial, &named);
            return Some(if is_space(resolver, site, &name) {
                found
            } else {
                Qualified { resolution: lead, ..found }
            });
        };
        let one = || Resolution::declared(files, partial, &nodes).declaration();
        if !left && !nodes.is_empty() && one().is_none() {
            return Some(Qualified::named(name));
        }
        let node = site.pick(&nodes, left)?;
        let found = Qualified::named([base, parts].concat());
        let known = !left || site.role != Role::Type;
        let lead = Resolution::declared(files, partial, &[node]);
        Some(if known { Qualified { resolution: lead, ..found } } else { found })
    })
}
