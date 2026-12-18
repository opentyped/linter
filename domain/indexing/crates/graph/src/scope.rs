//! Where names mean something, and what they come to: the scopes a name is looked for in, what
//! each answers, a site, and where it leads.

mod binding;
mod lead;
mod site;
mod whole;

use lang::{Here, Inherited, Kind};

pub(crate) use binding::Binding;
pub(crate) use lead::{Lead, Passed};
pub(crate) use site::Site;
pub(crate) use whole::Whole;

use crate::{
    module::{Modules, Place},
    symbol::{Declaration, Table},
};

/// A region in which names are bound, where files are modules: each answers only from what it
/// holds.
pub(crate) enum Scope<'a> {
    /// What the type around declares in this file.
    Body(Declaration<'a>),
    /// What the types around inherit, where the language says a type has it.
    Ancestors(Declaration<'a>),
    /// The imports nearest to the name that give its first part.
    Imports(Declaration<'a>),
    /// What the modules around declare in this file; not what a type does.
    Module(Declaration<'a>),
    /// What the files of its module declare, in the symbol table.
    Siblings(Place<'a>, &'a Table<'a>),
    /// The imports of everything around.
    Globs(Declaration<'a>),
}

impl<'a> Scope<'a> {
    /// Those a member of the type around `from` is looked for in; where it may be a value too,
    /// what the types around inherit after that.
    pub(crate) fn members(from: Declaration<'a>, near: bool) -> Vec<Self> {
        let mut chain = vec![Self::Body(from)];
        chain.extend(near.then_some(Self::Ancestors(from)));
        chain
    }

    /// Those any other name written in `from`, as `parts`, is looked for in, of `modules`, the
    /// innermost first.
    pub(crate) fn chain(
        from: Declaration<'a>,
        modules: &'a Modules<'_>,
        parts: &[String],
    ) -> Vec<Self> {
        let mut chain = vec![Self::Imports(from)];
        chain.extend(Self::beside(from, modules, parts));
        chain.push(Self::Globs(from));
        chain
    }

    /// Those of what is beside `from`: the modules around it in its file, then the files of its
    /// module, of `modules`, where `parts` is looked for.
    pub(crate) fn beside(
        from: Declaration<'a>,
        modules: &'a Modules<'_>,
        parts: &[String],
    ) -> Vec<Self> {
        let mut beside = vec![Self::Module(from)];
        beside.extend(Self::siblings(from, modules, parts));
        beside
    }

    /// The files of the module of `from`, where `parts` is looked for; none in a namespace that
    /// has no name.
    fn siblings(from: Declaration<'a>, modules: &'a Modules<'_>, parts: &[String]) -> Option<Self> {
        let language = from.file().language.as_ref()?;
        let home = modules.home(from.node.file);
        let files = modules.of(language)?.get(home);
        let nameless = language.imports().here == Here::Namespace && home.is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        (!nameless).then_some(Self::Siblings(place, from.table))
    }

    /// What `parts`, a name in its parts, is here.
    pub(crate) fn bind(&self, parts: &[String]) -> Binding<'a> {
        match self {
            Self::Body(from) => Binding::declared(from.member(&parts[0])),
            Self::Ancestors(from) => Self::inherits(*from),
            Self::Imports(from) => from
                .bindings(&parts[0])
                .first()
                .map_or(Binding::Unbound, |one| Binding::Imported(one)),
            Self::Module(from) => Self::enclosing(*from, parts),
            Self::Siblings(place, table) => Binding::declared(place.declared(table)),
            Self::Globs(from) => Binding::opened(from.opening(&parts[0]).collect()),
        }
    }

    /// Whether the types around `from` have what they inherit, as its language says.
    fn inherits(from: Declaration<'a>) -> Binding<'a> {
        let language = from.file().language.as_ref();
        let inherits =
            language.is_some_and(|it| it.imports().scope.inherited != Inherited::Nothing);
        if inherits { Binding::Inherited } else { Binding::Unbound }
    }

    /// What a module around `from` in its file declares by `parts`. Of what a function around it
    /// declares by that name, whether it is meant there or something outside, the block it is in
    /// and where it is written say: neither is known.
    fn enclosing(from: Declaration<'a>, parts: &[String]) -> Binding<'a> {
        // What is in a type is not called by its name alone.
        let around =
            from.upward().filter(|one| !one.node.kind.is_type() && one.node.kind != Kind::Impl);
        for one in around {
            let names: Vec<&str> =
                one.around().into_iter().chain(parts.iter().map(String::as_str)).collect();
            let Some(node) = from.table.nested.get(from.node.file, &names) else {
                continue;
            };
            let module = one.node.kind == Kind::Module || one.node.parent.is_none();
            return if module { Binding::Declared(node.into()) } else { Binding::Unknown };
        }
        Binding::Unbound
    }
}

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}
