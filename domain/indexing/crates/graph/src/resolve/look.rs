//! What a name written in the code means: looked for through the scopes around it where files are
//! modules, and by its qualified name where none is.

use itertools::Itertools as _;
use lang::{DeclarationId, Here, Import, Path};

use super::{
    Binding, Resolution, Resolver, Role, Scope, Site, Supertypes, Want, locator, namespace,
};
use crate::{Name, Target, symbol::kept};

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local.
pub(crate) fn look(
    resolver: &Resolver,
    site: Site,
    want: Want,
    path: &Path,
) -> Option<(Name, Resolution)> {
    let imports = &site.language.definition.imports;
    if imports.here == Here::Nothing {
        return namespace::look(resolver, site, want, path);
    }
    let written = || Name::new(&path.text);
    match want.role {
        Role::Path => Some((Name::of(imports, path, &[]), import(resolver, site, path))),
        Role::Member => member(resolver, site, want, path).map(|lead| (written(), lead)),
        _ if path.rooted => Some((written(), locator::lead(resolver, site, want, path, &[]))),
        Role::Near => {
            let near = member(resolver, site, want, path).map(|lead| (written(), lead));
            near.or_else(|| look(resolver, site, Want { role: Role::Value, ..want }, path))
        }
        Role::Value | Role::Type => named(resolver, site, want, path),
    }
}

/// Where the import of `path` at `site` leads: a module; else what it is of when it is of no
/// module, something in the file itself, as in `use Role::Name`, or a file that is no code, as
/// in `import "./style.css"`.
fn import(resolver: &Resolver, site: Site, path: &Path) -> Resolution {
    let found = locator::lead(resolver, site, Want::PATH, path, &[]);
    if !found.is_unknown() {
        return found;
    }
    let imports = &site.language.definition.imports;
    let parts = imports.split(&path.text, &imports.separator);
    let beside = Scope::beside(site.from, &resolver.modules, &parts);
    let bound =
        |scope: &Scope| settle(resolver, site, Want::PATH, &parts, scope.bind(resolver, &parts));
    let near = beside.iter().find_map(bound);
    let file =
        || locator::file(resolver, site, path).map(|file| Resolution::Target(Target::File(file)));
    near.or_else(file).unwrap_or(found)
}

/// The member of the type around `site` that `path`, wanted as `want`, is, or starts with where it
/// may be a value too, when nothing local is. Where what a type inherits is its own, and is not
/// known, that is unknown.
fn member(resolver: &Resolver, site: Site, want: Want, path: &Path) -> Option<Resolution> {
    let near = want.role == Role::Near;
    let parts = [if near { site.near(path)? } else { path.text.clone() }];
    let scopes = Scope::members(site.from, near);
    let bound = |scope: &Scope| settle(resolver, site, want, &parts, scope.bind(resolver, &parts));
    scopes.iter().find_map(bound)
}

/// What `path`, neither a member nor from the root, wanted as `want`, is at `site`, and its name in
/// full: what the scopes around say, else unknown, or where a path of several parts leads.
fn named(resolver: &Resolver, site: Site, want: Want, path: &Path) -> Option<(Name, Resolution)> {
    let imports = &site.language.definition.imports;
    let parts = imports.split(&path.text, imports.member());
    let parts: Vec<String> =
        parts.iter().flat_map(|part| imports.split(part, &imports.separator)).collect();
    if site.from.is_local(want.role.space()?, parts.first()?, site.at) {
        return None;
    }
    let written = || Name::new(&path.text);
    for scope in Scope::chain(site.from, &resolver.modules, &parts) {
        let binding = scope.bind(resolver, &parts);
        let name = binding.import().map(|one| Name::of(imports, one.bound(), &parts[1..]));
        if let Some(lead) = settle(resolver, site, want, &parts, binding) {
            return Some((name.unwrap_or_else(written), lead));
        }
    }
    // Declared and imported nowhere, the language has it for everyone; what starts with no
    // known name is named all the same, and where it is, is unknown.
    let one = parts.len() == 1;
    let lead = if one {
        Resolution::Target(Target::Unknown)
    } else {
        locator::lead(resolver, site, want, path, &[])
    };
    Some((written(), lead))
}

/// What `binding`, a scope's answer for `parts` wanted as `want` at `site`, comes to; nothing when
/// it is not there.
fn settle(
    resolver: &Resolver,
    site: Site,
    want: Want,
    parts: &[String],
    binding: Binding,
) -> Option<Resolution> {
    match binding {
        Binding::Unbound => None,
        Binding::Unknown => Some(Resolution::Target(Target::Unknown)),
        Binding::Declared(id) => Some(Resolution::Declaration(id)),
        Binding::Imported(one) => {
            Some(locator::lead(resolver, site.import(one), Want::PATH, one.bound(), &parts[1..]))
        }
        Binding::Globs(globs) => opened(resolver, site, &globs, parts),
        Binding::Inherited => inherited(resolver, site, want, &parts[0]),
    }
}

/// What `name`, wanted as `want`, is of what the types around `site` inherit, the innermost first.
/// It is not known when something they extend is not here, and may have it.
fn inherited(resolver: &Resolver, site: Site, want: Want, name: &str) -> Option<Resolution> {
    let look =
        |site: Site, want: Want, path: &Path| look(resolver, site, want, path)?.1.declaration();
    let types = site.from.upward().filter(|one| one.node.declaration.kind.is_type());
    let supertypes = |of: DeclarationId| Supertypes::of(resolver, of, &look);
    let mut found = types.map(|of| supertypes(of.id()).member(want, site.language, name));
    found.find_map(|found| found).map(|found| found.resolution)
}

/// What `parts` are of what `globs`, imports of everything at `site`, give: used there as if an
/// import had named it.
fn opened(
    resolver: &Resolver,
    site: Site,
    globs: &[&Import],
    parts: &[String],
) -> Option<Resolution> {
    let key = (globs.iter().map(|one| kept(one)).collect(), parts.to_vec());
    let work = || open_in(resolver, site, globs, parts);
    resolver.opened.get_or(site.from.node.file, key, work)
}

/// What `parts` are of what `opens` give at `site`: the declaration all that know one agree on,
/// else the one that passes something on from outside.
fn open_in(
    resolver: &Resolver,
    site: Site,
    opens: &[&Import],
    parts: &[String],
) -> Option<Resolution> {
    let opened = opens
        .iter()
        .map(|open| locator::lead(resolver, site.import(open), Want::PATH, open.bound(), parts));
    let (known, rest): (Vec<Resolution>, Vec<Resolution>) =
        opened.partition(|found| found.declaration().is_some());
    if !known.is_empty() {
        known.iter().map(Resolution::declaration).all_equal_value().ok()?;
        return known.into_iter().next();
    }
    rest.into_iter().filter(|found| !found.origins().is_empty()).exactly_one().ok()
}
