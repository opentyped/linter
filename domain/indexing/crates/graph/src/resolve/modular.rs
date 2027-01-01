//! The lookup where files are modules: a name is looked for through the scopes around it, and a
//! path where it leads.

use itertools::Itertools as _;
use lang::{DeclarationId, definition::modules::Home, unit::import::Items};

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
    let lookup = ModuleLookup { env, site, want };
    let written = || Name::new(&path.text);
    match want.role {
        Role::Path => Some((Name::of(system, path, &[]), import(env, site, path))),
        Role::Method => Some((written(), lookup.method(&path.text))),
        Role::Member if want.arity.is_some() => Some((written(), lookup.method(&path.text))),
        Role::Member => lookup.member(path).map(|lead| (written(), lead)),
        _ if path.rooted => Some((written(), path::lead(env, site, want, path, &[]))),
        Role::Near => {
            let near = lookup.member(path).map(|lead| (written(), lead));
            near.or_else(|| look(env, site, Want { role: Role::Value, ..want }, path))
        }
        Role::Value | Role::Type => lookup.named(path),
    }
}

/// Where the import of `path` at `site` leads: a module; else what it is of when it is of no
/// module, something in the file itself, as in `use Role::Name`, or a file that is no code, as
/// in `import "./style.css"`.
fn import(env: &Environment, site: Site, path: &lang::unit::Name) -> Resolution {
    let system = &site.language.definition.modules;
    let found = path::lead(env, site, Want::PATH, path, &[]);
    if !found.is_unknown() || (path.rooted && system.has_file_modules()) {
        return found;
    }
    let parts = system.split(&path.text, &system.separator);
    let lookup = ModuleLookup { env, site, want: Want::PATH };
    let near = lookup.first(&parts, Scope::beside(site, &env.modules, &parts));
    let file = || path::file(env, site, path).map(Resolution::File);
    near.or_else(file).unwrap_or(found)
}

/// Bindings are interpreted at the caller's site until an import moves the lookup.
struct ModuleLookup<'r, 'a> {
    env: &'r Environment<'a>,
    site: Site<'a>,
    want: Want,
}

impl<'r> ModuleLookup<'r, '_> {
    fn member(&self, path: &lang::unit::Name) -> Option<Resolution> {
        let near = self.want.role == Role::Near;
        let parts = [if near { self.site.near(path)? } else { path.text.clone() }];
        self.first(&parts, Scope::members(self.site.from, near))
    }

    fn first(
        &self,
        parts: &[String],
        scopes: impl IntoIterator<Item = Scope<'r>>,
    ) -> Option<Resolution> {
        scopes.into_iter().find_map(|scope| self.settle(parts, scope.bind(self.env, parts)))
    }

    /// An unbound qualified path may still identify a module.
    fn named(&self, path: &lang::unit::Name) -> Option<(Name, Resolution)> {
        let Self { env, site, want } = *self;
        let system = &site.language.definition.modules;
        let parts = system.split(&path.text, system.member());
        let parts: Vec<String> =
            parts.iter().flat_map(|part| system.split(part, &system.separator)).collect();
        if site.units.is_local(site.from, want.role.space()?, parts.first()?, site.at) {
            return None;
        }
        // A class in a namespace can extend another class nested in the same outer type.
        if system.home == Home::Namespace
            && want.role == Role::Type
            && let [name] = parts.as_slice()
            && let Some(nested) = site.upward().find_map(|of| {
                env.table
                    .members
                    .has(of.id, name)
                    .iter()
                    .copied()
                    .find(|&id| site.units.declaration(id).syntax.kind.is_type())
            })
        {
            return Some((Name::new(name), Resolution::Declaration(nested)));
        }
        let (name, target) = match self.scoped(&parts) {
            Some(bound) => bound,
            None if parts.len() == 1 => (None, Resolution::UNKNOWN),
            None => (None, path::lead(env, site, want, path, &[])),
        };
        Some((name.unwrap_or_else(|| Name::new(&path.text)), target))
    }

    /// Preserve an import's qualified name even when the caller uses an alias.
    fn scoped(&self, parts: &[String]) -> Option<(Option<Name>, Resolution)> {
        let system = &self.site.language.definition.modules;
        Scope::chain(self.site, &self.env.modules, parts).find_map(|scope| {
            let binding = scope.bind(self.env, parts);
            let name = binding.import().map(|one| Name::of(system, one.bound(), &parts[1..]));
            self.settle(parts, binding).map(|target| (name, target))
        })
    }

    fn settle(&self, parts: &[String], binding: Binding) -> Option<Resolution> {
        match binding {
            Binding::Unbound => None,
            Binding::Unknown => Some(Resolution::UNKNOWN),
            Binding::Resolved(found) => Some(found),
            Binding::Imported(one) => Some(self.imported(one, &parts[1..])),
            Binding::Globs(globs) => self.open_in(&globs, parts),
            Binding::Inherited => self.inherited(&parts[0]),
        }
    }

    /// A direct alias can name an item in an inline module, just as its import does.
    fn imported(&self, one: Import, rest: &[String]) -> Resolution {
        let site = self.site.import(&one);
        if rest.is_empty() && site.language.definition.modules.has_file_modules() {
            return import(self.env, site, one.bound());
        }
        path::lead(self.env, site, Want::PATH, one.bound(), rest)
    }

    /// Search enclosing types from the inside out. An unknown base may supply the member.
    fn inherited(&self, name: &str) -> Option<Resolution> {
        let Self { env, site, want } = *self;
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
    fn open_in(&self, opens: &[Import], parts: &[String]) -> Option<Resolution> {
        let (env, site) = (self.env, self.site);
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

    /// An inherited method belongs to the inner class before any enclosing class is searched.
    fn method(&self, name: &str) -> Resolution {
        let Self { env, site, want } = *self;
        let look =
            |site, want, path: &lang::unit::Name| look(env, site, want, path)?.1.declaration();
        let mut classes = site.upward().filter(|one| one.syntax.kind.is_type());
        let search =
            |class: &crate::Declaration| Supertypes::of(env, class.id, &look).method(want, name);
        if want.role == Role::Member {
            return classes.next().and_then(search).unwrap_or(Resolution::UNKNOWN);
        }
        classes.find_map(search).unwrap_or_else(|| self.static_method(name))
    }

    /// A named static import takes precedence over wildcard imports.
    fn static_method(&self, name: &str) -> Resolution {
        let (env, site) = (self.env, self.site);
        let imports = env.table.imports.innermost(site.from, name);
        let named = imports.iter().copied().filter(|one| one.items == Items::StaticMembers);
        match Binding::named(named) {
            Binding::Imported(one) => self.candidate(one, &[]).unwrap_or(Resolution::UNKNOWN),
            Binding::Unbound => self.wildcard_method(name),
            _ => Resolution::UNKNOWN,
        }
    }

    fn wildcard_method(&self, name: &str) -> Resolution {
        let site = self.site;
        let opens = self
            .env
            .table
            .imports
            .opening(site.from, name)
            .filter(|one| one.items == Items::StaticMembers);
        let parts = [name.to_owned()];
        let mut found = opens.filter_map(|one| self.candidate(one, &parts));
        let Some(first) = found.next() else { return Resolution::UNKNOWN };
        if found.all(|other| other.declaration() == first.declaration()) {
            first
        } else {
            Resolution::UNKNOWN
        }
    }

    fn candidate(&self, import: Import, rest: &[String]) -> Option<Resolution> {
        let Self { env, site, want } = *self;
        let found = path::lead(env, site.import(&import), Want::PATH, import.bound(), rest);
        // A path identifies the group. Resolution::told keeps overloaded imports file-only.
        let member = site.units.declaration(found.declaration()?);
        let group = env.table.members.has(member.syntax.parent?, &member.syntax.name);
        let caller = site.units.namespace(site.units.file_of(site.from));
        let same_package = site.units.namespace(member.file) == caller;
        group.iter().find_map(|&id| {
            let method = site.units.declaration(id);
            let syntax = &method.syntax;
            let visible = syntax.is_public() || (same_package && !syntax.is_private());
            (visible && syntax.signature.is_static && want.accepts(method))
                .then_some(Resolution::Declaration(id))
        })
    }
}
