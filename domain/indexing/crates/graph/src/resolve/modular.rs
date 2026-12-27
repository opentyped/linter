//! The lookup where files are modules: a name is looked for through the scopes around it, and a
//! path where it leads.

use itertools::Itertools as _;
use lang::{
    DeclarationId,
    unit::{declaration::Kind, import::Items},
};

use super::{Binding, Environment, Member, Resolution, Role, Scope, Site, Supertypes, Want, path};
use crate::{Name, symbol::Import};

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
) -> Option<(Name, Resolution)> {
    let system = &site.language.definition.modules;
    let written = || Name::new(&path.text);
    match want.role {
        Role::Path => Some((Name::of(system, path, &[]), import(env, site, path))),
        Role::Method => Some((written(), method(env, site, want, &path.text))),
        Role::Member => member(env, site, want, path).map(|lead| (written(), lead)),
        _ if path.rooted => Some((written(), path::lead(env, site, want, path, &[]))),
        Role::Near => {
            let near = member(env, site, want, path).map(|lead| (written(), lead));
            near.or_else(|| look(env, site, Want { role: Role::Value, ..want }, path))
        }
        Role::Value | Role::Type => named(env, site, want, path),
    }
}

/// Where the import of `path` at `site` leads: a module; else what it is of when it is of no
/// module, something in the file itself, as in `use Role::Name`, or a file that is no code, as
/// in `import "./style.css"`.
fn import(env: &Environment, site: Site, path: &lang::unit::Name) -> Resolution {
    let found = path::lead(env, site, Want::PATH, path, &[]);
    if !found.is_unknown() {
        return found;
    }
    let system = &site.language.definition.modules;
    let parts = system.split(&path.text, &system.separator);
    let near = first(env, site, Want::PATH, &parts, Scope::beside(site, &env.modules, &parts));
    let file = || path::file(env, site, path).map(Resolution::File);
    near.or_else(file).unwrap_or(found)
}

/// The member of the type around `site` that `path`, wanted as `want`, is, or starts with where it
/// may be a value too, when nothing local is. Where what a type inherits is its own, and is not
/// known, that is unknown.
fn member(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
) -> Option<Resolution> {
    let near = want.role == Role::Near;
    let parts = [if near { site.near(path)? } else { path.text.clone() }];
    first(env, site, want, &parts, Scope::members(site.from, near))
}

/// What the first of `scopes` that binds `parts`, wanted as `want` at `site`, comes to.
fn first<'a>(
    env: &Environment<'a>,
    site: Site,
    want: Want,
    parts: &[String],
    scopes: impl IntoIterator<Item = Scope<'a>>,
) -> Option<Resolution> {
    scopes.into_iter().find_map(|scope| settle(env, site, want, parts, scope.bind(env, parts)))
}

/// What `path`, neither a member nor from the root, wanted as `want`, is at `site`, and its name in
/// full: what the scopes around say, else unknown, or where a path of several parts leads.
fn named(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
) -> Option<(Name, Resolution)> {
    let system = &site.language.definition.modules;
    let parts = system.split(&path.text, system.member());
    let parts: Vec<String> =
        parts.iter().flat_map(|part| system.split(part, &system.separator)).collect();
    if site.units.is_local(site.from, want.role.space()?, parts.first()?, site.at) {
        return None;
    }
    let (name, target) = scoped(env, site, want, &parts)
        .unwrap_or_else(|| (None, unbound(env, site, want, path, parts.len())));
    Some((name.unwrap_or_else(|| Name::new(&path.text)), target))
}

/// Preserve an import's qualified name even when the caller uses an alias.
fn scoped(
    env: &Environment,
    site: Site,
    want: Want,
    parts: &[String],
) -> Option<(Option<Name>, Resolution)> {
    let system = &site.language.definition.modules;
    Scope::chain(site, &env.modules, parts).find_map(|scope| {
        let binding = scope.bind(env, parts);
        let name = binding.import().map(|one| Name::of(system, one.bound(), &parts[1..]));
        settle(env, site, want, parts, binding).map(|target| (name, target))
    })
}

/// An unbound qualified path may still identify a module.
fn unbound(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
    parts: usize,
) -> Resolution {
    if parts == 1 { Resolution::UNKNOWN } else { path::lead(env, site, want, path, &[]) }
}

/// What `binding`, a scope's answer for `parts` wanted as `want` at `site`, comes to; nothing when
/// it is not there.
fn settle(
    env: &Environment,
    site: Site,
    want: Want,
    parts: &[String],
    binding: Binding,
) -> Option<Resolution> {
    match binding {
        Binding::Unbound => None,
        Binding::Unknown => Some(Resolution::UNKNOWN),
        Binding::Resolved(found) => Some(found),
        Binding::Imported(one) => {
            Some(path::lead(env, site.import(&one), Want::PATH, one.bound(), &parts[1..]))
        }
        Binding::Globs(globs) => open_in(env, site, &globs, parts),
        Binding::Inherited => inherited(env, site, want, &parts[0]),
    }
}

/// What `name`, wanted as `want`, is of what the types around `site` inherit, the innermost first.
/// It is not known when something they extend is not here, and may have it.
/// What they extend is looked up here too: it is in a file of their family, whose files are
/// modules as theirs are.
fn inherited(env: &Environment, site: Site, want: Want, name: &str) -> Option<Resolution> {
    let look = |site: Site, want: Want, path: &lang::unit::Name| {
        look(env, site, want, path)?.1.declaration()
    };
    let types = site.units.upward(site.from).filter(|one| one.syntax.kind.is_type());
    let supertypes = |of: DeclarationId| Supertypes::of(env, of, &look);
    let mut found = types.map(|of| supertypes(of.id).member(want, site.language, name));
    found.find_map(|found| found).map(|member| match member {
        Member::Declared(own) => Resolution::declared(env.units, &env.table.partial, &own),
        Member::Unknown => Resolution::UNKNOWN,
    })
}

/// What `parts` are of what `opens` give at `site`: the declaration all that know one agree on,
/// else the one that passes something on from outside.
fn open_in(
    env: &Environment,
    site: Site,
    opens: &[Import],
    parts: &[String],
) -> Option<Resolution> {
    let opened = opens
        .iter()
        .map(|open| path::lead(env, site.import(open), Want::PATH, open.bound(), parts));
    let (known, rest): (Vec<Resolution>, Vec<Resolution>) =
        opened.partition(|found| found.declaration().is_some());
    if !known.is_empty() {
        known.iter().map(Resolution::declaration).all_equal_value().ok()?;
        return known.into_iter().next();
    }
    rest.into_iter().filter(|found| !found.origins().is_empty()).exactly_one().ok()
}

/// Method names are independent of fields, nested types and local variables.
fn method(env: &Environment, site: Site, want: Want, name: &str) -> Resolution {
    let classes = site.upward().filter(|one| one.syntax.kind.is_type());
    for class in classes {
        let methods = env.table.members.has(class.id, name);
        if let Some(&id) =
            methods.iter().find(|&&id| site.units.declaration(id).syntax.kind == Kind::Method)
        {
            return Resolution::Declaration(id);
        }
    }
    inherited(env, site, want, name).unwrap_or_else(|| static_method(env, site, want, name))
}

/// A named static import takes precedence over wildcard imports.
fn static_method(env: &Environment, site: Site, want: Want, name: &str) -> Resolution {
    let imports = env.table.imports.innermost(site.units, site.from, name);
    let named: Vec<_> =
        imports.into_iter().filter(|one| one.items == Items::StaticMembers).collect();
    match Binding::named(&named) {
        Binding::Imported(one) => {
            candidate(env, site, want, one, &[]).unwrap_or(Resolution::UNKNOWN)
        }
        Binding::Unbound => wildcard_method(env, site, want, name),
        _ => Resolution::UNKNOWN,
    }
}

fn wildcard_method(env: &Environment, site: Site, want: Want, name: &str) -> Resolution {
    let opens = Import::opening(site.units, site.from, name)
        .filter(|one| one.items == Items::StaticMembers);
    let parts = [name.to_owned()];
    let mut found = opens.filter_map(|one| candidate(env, site, want, one, &parts));
    let Some(first) = found.next() else { return Resolution::UNKNOWN };
    if found.all(|other| other.declaration() == first.declaration()) {
        first
    } else {
        Resolution::UNKNOWN
    }
}

fn candidate(
    env: &Environment,
    site: Site,
    want: Want,
    import: Import,
    rest: &[String],
) -> Option<Resolution> {
    let found = path::lead(env, site.import(&import), Want::PATH, import.bound(), rest);
    let method = site.units.declaration(found.declaration()?);
    let signature = &method.syntax.signature;
    let visible = method.syntax.public
        || site.units.namespace(method.file) == site.units.namespace(site.units.file_of(site.from));
    (visible && signature.is_static && !signature.private && want.accepts(method)).then_some(found)
}
