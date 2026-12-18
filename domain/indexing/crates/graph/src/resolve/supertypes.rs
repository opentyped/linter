//! The types a type extends, and theirs.

use std::collections::HashSet;

use lang::{
    DeclarationId, Language,
    definition::scope::Inheritance,
    unit::{Name, declaration::Kind},
};

use super::{Environment, Role, Site, Want};

/// What a type written where another is extended is: how the lookup that asks of supertypes finds
/// them, for it is that lookup's own question.
pub(crate) type Look<'l, 'a> = dyn Fn(Site<'a>, Want, &Name) -> Option<DeclarationId> + 'l;

/// One of the types a type extends, or theirs.
pub(crate) enum Supertype {
    /// A type of the project.
    Known(DeclarationId),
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
    /// Nothing more: its list ends, or it is in no language.
    Nothing,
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
        let mut unknown = false;
        for supertype in self {
            let Supertype::Known(above) = supertype else {
                unknown = true;
                continue;
            };
            let fits =
                |own: &DeclarationId| want.fits(units.declaration(*own), &table.arity, language);
            let own: Vec<DeclarationId> = table.has(above, name).into_iter().filter(fits).collect();
            if !own.is_empty() {
                return Some(Member::Declared(own));
            }
        }
        unknown.then_some(Member::Unknown)
    }

    /// What the part `part` says it extends at `at`, as `look` finds it in what `env` knows.
    fn read(
        env: &Environment<'a>,
        look: &Look<'_, 'a>,
        part: DeclarationId,
        at: usize,
    ) -> Extended {
        let units = env.units;
        let node = units.declaration(part);
        let file = &units.files[node.file as usize];
        let (Some(language), Some(parent)) = (&file.language, node.syntax.parent) else {
            return Extended::Nothing;
        };
        let inherited = language.definition.modules.scope.inheritance;
        let Some(above) = inherited.of(node.syntax.kind, &node.syntax.signature.implements).get(at)
        else {
            return Extended::Nothing;
        };
        let above = above.split('(').next().unwrap_or_default();
        let arity = language.definition.modules.arity(above);
        let above = language.definition.modules.plain(above);
        let (text, rooted) = language.definition.modules.unrooted(above.trim());
        let path = Name { text: text.to_owned(), member: None, rooted };
        // What it extends is said outside it.
        let (site, want) = (Site::new(units, parent, language), Want { role: Role::Type, arity });
        let kind = |id: DeclarationId| units.declaration(id).syntax.kind;
        let Some(above) = look(site, want, &path).filter(|above| kind(*above).is_type()) else {
            return Extended::Supertype(Supertype::Unknown);
        };
        let first = inherited == Inheritance::First && node.syntax.kind == Kind::Class;
        if first && kind(above) == Kind::Interface {
            return Extended::Interface;
        }
        Extended::Supertype(Supertype::Known(above))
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
        loop {
            let (env, look) = (self.env, self.look);
            let (part, at) = self.pending.last_mut()?;
            let extended = Self::read(env, look, *part, *at);
            *at += 1;
            match extended {
                Extended::Supertype(Supertype::Known(above)) => {
                    self.entered = Some(above);
                    return Some(Supertype::Known(above));
                }
                Extended::Supertype(Supertype::Unknown) => return Some(Supertype::Unknown),
                Extended::Interface => {}
                Extended::Nothing => _ = self.pending.pop(),
            }
        }
    }
}
