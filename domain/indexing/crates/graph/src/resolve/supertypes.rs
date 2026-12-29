//! The types a type extends, and theirs.

use std::collections::HashSet;

use lang::{
    DeclarationId, Language,
    definition::scope::Inheritance,
    unit::{
        Name,
        declaration::{Kind, Visibility},
    },
};

use super::{Environment, Resolution, Role, Site, Want};
use crate::{Declaration, unit::Units};

/// What a type written where another is extended is: how the lookup that asks of supertypes finds
/// them, for it is that lookup's own question.
pub(crate) type Look<'l, 'a> = dyn Fn(Site<'a>, Want, &Name) -> Option<DeclarationId> + 'l;

/// One of the types a type extends, or theirs.
pub(crate) enum Supertype {
    /// A type of the project.
    Known(DeclarationId),
    /// Another part of this class may name its only base class.
    PossibleInterface,
    /// Something it says it extends that is not here, and may have anything.
    Unknown,
}

/// What the types a type extends have by a name.
pub(crate) enum Member {
    /// These declarations, of the first of them that has it.
    Declared(Vec<DeclarationId>),
    /// Not known: one of them that is not here may have it.
    Unknown,
}

/// What a part of a type says it extends at one place of its list.
enum Extended {
    /// One of its supertypes.
    Supertype(Supertype),
    /// An interface a class implements, where a class has only from the first class it extends.
    Interface,
}

/// The types a type extends, then theirs, each before what it extends: the nearest first, and
/// those a type is said to extend again not again.
pub(crate) struct Supertypes<'r, 'a> {
    env: &'r Environment<'a>,
    look: &'r Look<'r, 'a>,
    /// The types whose supertypes are given already.
    seen: HashSet<DeclarationId>,
    /// The parts of types whose supertypes are being given, each with how many of them were.
    pending: Vec<(DeclarationId, usize)>,
    /// The type given last, whose own come next.
    entered: Option<DeclarationId>,
}

impl<'r, 'a> Supertypes<'r, 'a> {
    /// Those of the type `of`, each found by `look` as `env` knows the project.
    pub(crate) fn of(env: &'r Environment<'a>, of: DeclarationId, look: &'r Look<'r, 'a>) -> Self {
        let (seen, pending) = (HashSet::new(), Vec::new());
        Self { env, look, seen, pending, entered: Some(of) }
    }

    /// What `name`, wanted as `want` in `language`, is of them: of the first that has it, or not
    /// known, when one before is not here.
    pub(crate) fn member(self, want: Want, language: &Language, name: &str) -> Option<Member> {
        let (units, table) = (self.env.units, &self.env.table);
        let mut fallback = None;
        for supertype in self {
            let above = match supertype {
                Supertype::Known(above) => above,
                Supertype::Unknown => return Some(Member::Unknown),
                Supertype::PossibleInterface => {
                    fallback = Some(Member::Unknown);
                    continue;
                }
            };
            let fits =
                |own: &DeclarationId| want.fits(units.declaration(*own), &table.arity, language);
            let own: Vec<DeclarationId> = table.has(above, name).into_iter().filter(fits).collect();
            if !own.is_empty() {
                return Some(Member::Declared(own));
            }
        }
        fallback
    }

    /// Search the nearest class first. A local name hides outer and imported methods.
    pub(super) fn method(self, want: Want, name: &str) -> Option<Resolution> {
        let class = self.entered?;
        let env = self.env;
        let mut choice = MethodChoice::new(env.units, self.look, want);
        let package = env.units.namespace(env.units.file_of(class));
        let mut same_package = true;
        for owner in std::iter::once(Supertype::Known(class)).chain(self) {
            let Supertype::Known(id) = owner else { return Some(Resolution::UNKNOWN) };
            // A package member lost at an intermediate base is never inherited again.
            same_package &= env.units.namespace(env.units.file_of(id)) == package;
            for method in env.table.has(id, name) {
                let node = env.units.declaration(method);
                let visible = match node.syntax.visibility {
                    Visibility::Private => id == class,
                    Visibility::Package => same_package,
                    Visibility::Restricted | Visibility::Public => true,
                };
                if visible && choice.consider(node) {
                    return Some(Resolution::Selected(method));
                }
            }
        }
        choice.result()
    }

    /// A base type is named in the scope enclosing the declaration.
    fn resolve_parent(&self, site: Site<'a>, written: &str) -> Option<&'a Declaration> {
        let modules = &site.language.definition.modules;
        let base = written.split('(').next()?;
        let (text, rooted) = modules.unrooted(modules.plain(base).trim());
        let path = Name { text: text.to_owned(), member: None, rooted };
        let want = Want { role: Role::Type, arity: modules.arity(base) };
        let node = site.units.declaration((self.look)(site, want, &path)?);
        node.syntax.kind.is_type().then_some(node)
    }

    /// A missing entry ends this part's base list. An unresolved entry can still hide a member.
    fn read(&self, part: DeclarationId, at: usize) -> Option<Extended> {
        let units = self.env.units;
        let syntax = &units.declaration(part).syntax;
        let language = units.file(part).language.as_deref()?;
        let inheritance = language.definition.modules.scope.inheritance;
        let written = inheritance.of(syntax.kind, &syntax.signature.implements).get(at)?;
        let site = Site::new(units, syntax.parent?, language);
        let first = inheritance == Inheritance::First && syntax.kind == Kind::Class;
        Some(match self.resolve_parent(site, written) {
            Some(node) if first && node.syntax.kind == Kind::Interface => Extended::Interface,
            Some(node) => Extended::Supertype(Supertype::Known(node.id)),
            // A partial class can list an interface here and its base class in another part.
            None if first && self.env.table.partial.of(&part).len() > 1 => {
                Extended::Supertype(Supertype::PossibleInterface)
            }
            None => Extended::Supertype(Supertype::Unknown),
        })
    }
}

impl Iterator for Supertypes<'_, '_> {
    type Item = Supertype;

    fn next(&mut self) -> Option<Supertype> {
        if let Some(entered) = self.entered.take()
            && self.seen.insert(entered)
        {
            let parts = self.env.table.partial.of(&entered).iter().rev();
            self.pending.extend(parts.map(|part| (*part, 0)));
        }
        while let Some((part, at)) = self.pending.pop() {
            let Some(base) = self.read(part, at) else { continue };
            self.pending.push((part, at + 1));
            if let Extended::Supertype(supertype) = base {
                if let Supertype::Known(above) = supertype {
                    self.entered = Some(above);
                }
                return Some(supertype);
            }
        }
        None
    }
}

/// Choose between overloads and overrides, from the nearest type outward.
struct MethodChoice<'r, 'a> {
    units: Units<'a>,
    look: &'r Look<'r, 'a>,
    want: Want,
    named: bool,
    nearest: Option<&'a Declaration>,
    ambiguous: bool,
}

impl<'r, 'a> MethodChoice<'r, 'a> {
    fn new(units: Units<'a>, look: &'r Look<'r, 'a>, want: Want) -> Self {
        Self { units, look, want, named: false, nearest: None, ambiguous: false }
    }

    /// A fixed zero-argument method wins even if several variadic alternatives fit.
    fn consider(&mut self, node: &'a Declaration) -> bool {
        if node.syntax.kind != Kind::Method {
            return false;
        }
        self.named = true;
        if !self.want.accepts(node) {
            return false;
        }
        if let Some(first) = self.nearest {
            self.ambiguous |= !self.overrides(first, node);
        } else {
            self.nearest = Some(node);
        }
        node.syntax.signature.params.is_empty()
    }

    fn result(self) -> Option<Resolution> {
        match self.nearest {
            Some(one) if !self.ambiguous => Some(Resolution::Selected(one.id)),
            _ => self.named.then_some(Resolution::UNKNOWN),
        }
    }

    fn overrides(&self, a: &Declaration, b: &Declaration) -> bool {
        let (left, right) = (&a.syntax.signature, &b.syntax.signature);
        a.syntax.parent != b.syntax.parent
            && left.variadic == right.variadic
            && left.params.len() == right.params.len()
            && left.params.iter().zip(&right.params).all(|(x, y)| {
                let (Some(x), Some(y)) = (&x.written, &y.written) else { return false };
                x.text == y.text
                    && self.types(a, x).is_some_and(|ids| Some(ids) == self.types(b, y))
            })
    }

    /// Equal spellings may refer to different imports. Primitives have no type references.
    fn types(
        &self,
        method: &Declaration,
        written: &lang::unit::declaration::WrittenType,
    ) -> Option<Vec<DeclarationId>> {
        let span = written.span?;
        let file = method.file.index();
        let language = self.units.files[file].language.as_deref()?;
        let site = Site::new(self.units, method.id, language);
        let references = &self.units.links[file].references;
        let first = references.partition_point(|item| item.location.span.start < span.start);
        references[first..]
            .iter()
            .take_while(|item| item.location.span.start < span.end)
            .map(|item| (self.look)(site, Want::of(Role::Type), &item.name))
            .collect()
    }
}
