//! The scopes a name is looked for in, where files are modules.

use std::iter::once;

use lang::{
    DeclarationId,
    definition::{modules::Home, scope::Inheritance},
    unit::declaration::Kind,
};

use super::{Binding, Environment, Site};
use crate::{
    Declaration,
    module::{Modules, Place},
    symbol::Import,
    unit::Units,
};

/// A region in which names are bound, where files are modules: each answers only from what it
/// holds.
pub(crate) enum Scope<'a> {
    /// What the type around the declaration declares in this file.
    Body(DeclarationId),
    /// What the types around the declaration inherit, where the language says a type has it.
    Ancestors(DeclarationId),
    /// The imports nearest to the name that give its first part.
    Imports(DeclarationId),
    /// What the modules around the declaration declare in this file; not what a type does.
    Module(DeclarationId),
    /// What the files of its module declare.
    Siblings(DeclarationId, Place<'a>),
    /// The imports of everything around the declaration.
    Globs(DeclarationId),
}

impl<'a> Scope<'a> {
    /// Those a member of the type around `from` is looked for in; where it may be a value too,
    /// what the types around inherit after that.
    pub(crate) fn members(from: DeclarationId, near: bool) -> impl Iterator<Item = Self> {
        once(Self::Body(from)).chain(near.then_some(Self::Ancestors(from)))
    }

    /// Those any other name written at `site`, as `parts`, is looked for in, of `modules`, the
    /// innermost first.
    pub(crate) fn chain(
        site: Site,
        modules: &'a Modules,
        parts: &[String],
    ) -> impl Iterator<Item = Self> {
        let imports = site.import_scope();
        let beside = Self::beside(site, modules, parts);
        once(Self::Imports(imports)).chain(beside).chain(once(Self::Globs(imports)))
    }

    /// Those of what is beside `site`: the modules around it in its file, then the files of its
    /// module, of `modules`, where `parts` is looked for.
    pub(crate) fn beside(
        site: Site,
        modules: &'a Modules,
        parts: &[String],
    ) -> impl Iterator<Item = Self> {
        once(Self::Module(site.from)).chain(Self::siblings(site, modules, parts))
    }

    /// The files of the module of `site`, where `parts` is looked for; none in a namespace that
    /// has no name.
    fn siblings(site: Site, modules: &'a Modules, parts: &[String]) -> Option<Self> {
        let language = site.file().language.as_ref()?;
        let file = site.units.file_of(site.from);
        let home = modules.name(file);
        let files = modules.of(language)?.siblings(home, site.units, file);
        let nameless = language.definition.modules.home == Home::Namespace && home.is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        (!nameless).then_some(Self::Siblings(site.from, place))
    }

    /// What `parts`, a name in its parts, is here, as `env` knows the project.
    pub(crate) fn bind(&self, env: &Environment<'a>, parts: &[String]) -> Binding<'a> {
        let (units, table) = (env.units, &env.table);
        match self {
            Self::Body(from) => Binding::declared(table.nested.member(units, *from, &parts[0])),
            Self::Ancestors(from) => Self::inherits(units, *from),
            Self::Imports(from) => {
                Binding::named(&table.imports.innermost(units, *from, &parts[0]))
            }
            Self::Module(from) => Self::enclosing(env, *from, parts),
            Self::Siblings(from, place) => {
                Enclosing { env, from: *from }.resolve(place).unwrap_or(Binding::Unbound)
            }
            Self::Globs(from) => Binding::globs(Import::opening(units, *from, &parts[0]).collect()),
        }
    }

    /// Whether the types around the declaration `from` of `units` have what they inherit, as its
    /// language says.
    fn inherits(units: Units, from: DeclarationId) -> Binding<'a> {
        let language = units.file(from).language.as_ref();
        let inherits = language
            .is_some_and(|it| it.definition.modules.scope.inheritance != Inheritance::Nothing);
        if inherits { Binding::Inherited } else { Binding::Unbound }
    }

    /// What a module around the declaration `from` in its file declares by `parts`. Of what a
    /// function around it declares by that name, whether it is meant there or something outside,
    /// the block it is in and where it is written say: neither is known.
    fn enclosing(env: &Environment<'a>, from: DeclarationId, parts: &[String]) -> Binding<'a> {
        let mut around = env.units.upward(from).filter(|one| {
            let kind = one.syntax.kind;
            !kind.is_type() && kind != Kind::Impl
        });
        let scope = Enclosing { env, from };
        around.find_map(|one| scope.inside(one, parts)).unwrap_or(Binding::Unbound)
    }
}

/// Resolve a path in the caller's enclosing modules or their sibling files.
struct Enclosing<'r, 'a> {
    env: &'r Environment<'a>,
    from: DeclarationId,
}

impl<'a> Enclosing<'_, 'a> {
    /// Prefer an exact declaration. Only a nested module may forward an unmatched suffix.
    fn inside(&self, one: &Declaration, parts: &[String]) -> Option<Binding<'a>> {
        let env = self.env;
        let mut names = env.units.names_of(one.id);
        let prefix = names.len();
        names.extend(parts.iter().map(String::as_str));
        let module = one.syntax.kind == Kind::Module;
        if let Some(id) = env.table.nested.get(one.file, &names) {
            let known = module || one.syntax.parent.is_none();
            return Some(if known { Binding::declared(Some(id)) } else { Binding::Unknown });
        }
        if module && parts.len() > 1 { self.nested(one, &names, prefix) } else { None }
    }

    /// The first component after the enclosing module must name a module of its own.
    fn nested(&self, one: &Declaration, names: &[&str], prefix: usize) -> Option<Binding<'a>> {
        let env = self.env;
        let child = env.table.nested.get(one.file, &names[..=prefix])?;
        if env.units.declaration(child).syntax.kind != Kind::Module {
            return None;
        }
        let rest = names.iter().copied().map(str::to_owned).collect();
        let place = Place { files: vec![one.file].into(), rest };
        self.resolve(&place)
    }

    fn resolve(&self, place: &Place) -> Option<Binding<'a>> {
        let env = self.env;
        let node = place.declared(env.units, &env.table.nested)?;
        Some(Binding::Resolved(super::path::declared(env, self.from, place, node)))
    }
}
