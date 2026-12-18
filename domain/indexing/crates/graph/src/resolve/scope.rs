//! The scopes a name is looked for in, where files are modules.

use lang::{
    DeclarationId,
    definition::{modules::Home, scope::Inheritance},
    unit::declaration::Kind,
};

use super::{Binding, Resolver, Site};
use crate::{
    Declaration,
    module::{Modules, Place},
    symbol::ImportMap,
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
    Siblings(Place<'a>),
    /// The imports of everything around the declaration.
    Globs(DeclarationId),
}

impl<'a> Scope<'a> {
    /// Those a member of the type around `from` is looked for in; where it may be a value too,
    /// what the types around inherit after that.
    pub(crate) fn members(from: DeclarationId, near: bool) -> Vec<Self> {
        let mut chain = vec![Self::Body(from)];
        chain.extend(near.then_some(Self::Ancestors(from)));
        chain
    }

    /// Those any other name written at `site`, as `parts`, is looked for in, of `modules`, the
    /// innermost first.
    pub(crate) fn chain(site: Site, modules: &'a Modules<'_>, parts: &[String]) -> Vec<Self> {
        let mut chain = vec![Self::Imports(site.from)];
        chain.extend(Self::beside(site, modules, parts));
        chain.push(Self::Globs(site.from));
        chain
    }

    /// Those of what is beside `site`: the modules around it in its file, then the files of its
    /// module, of `modules`, where `parts` is looked for.
    pub(crate) fn beside(site: Site, modules: &'a Modules<'_>, parts: &[String]) -> Vec<Self> {
        let mut beside = vec![Self::Module(site.from)];
        beside.extend(Self::siblings(site, modules, parts));
        beside
    }

    /// The files of the module of `site`, where `parts` is looked for; none in a namespace that
    /// has no name.
    fn siblings(site: Site, modules: &'a Modules<'_>, parts: &[String]) -> Option<Self> {
        let language = site.file().language.as_ref()?;
        let home = modules.name(site.units.file_of(site.from));
        let files = modules.of(language)?.get(home);
        let nameless = language.definition.modules.home == Home::Namespace && home.is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        (!nameless).then_some(Self::Siblings(place))
    }

    /// What `parts`, a name in its parts, is here, as `resolver` knows the project.
    pub(crate) fn bind(&self, resolver: &Resolver<'a>, parts: &[String]) -> Binding<'a> {
        let (units, table) = (resolver.units, &resolver.table);
        match self {
            Self::Body(from) => Binding::declared(table.nested.member(units, *from, &parts[0])),
            Self::Ancestors(from) => Self::inherits(units, *from),
            Self::Imports(from) => table
                .imports
                .innermost(units, *from, &parts[0])
                .first()
                .map_or(Binding::Unbound, |one| Binding::Imported(*one)),
            Self::Module(from) => Self::enclosing(resolver, *from, parts),
            Self::Siblings(place) => Binding::declared(place.declared(units, &table.nested)),
            Self::Globs(from) => {
                Binding::globs(ImportMap::opening(units, *from, &parts[0]).collect())
            }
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
    fn enclosing(resolver: &Resolver, from: DeclarationId, parts: &[String]) -> Binding<'a> {
        let units = resolver.units;
        // What is in a type is not called by its name alone.
        let kind = |one: &Declaration| one.syntax.kind;
        let around =
            units.upward(from).filter(|one| !kind(one).is_type() && kind(one) != Kind::Impl);
        for one in around {
            let names: Vec<&str> = units
                .names_of(one.id)
                .into_iter()
                .chain(parts.iter().map(String::as_str))
                .collect();
            let Some(node) = resolver.table.nested.get(units.file_of(from), &names) else {
                continue;
            };
            let module = kind(one) == Kind::Module || one.syntax.parent.is_none();
            return if module { Binding::Declared(node) } else { Binding::Unknown };
        }
        Binding::Unbound
    }
}
