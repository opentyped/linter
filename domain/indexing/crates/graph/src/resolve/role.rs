//! The role a name plays where it is written, which decides what declaration it may be.

use lang::{
    DeclarationId, Language,
    unit::{declaration::Kind, locals::Space, reference},
};

use super::Occurrence;
use crate::{Declaration, symbol::ArityMap, unit::Units};

/// What a name is wanted as where it is written: what a declaration must be to be named there.
#[derive(Clone, Copy)]
pub(crate) struct Want {
    /// What it is the name of.
    pub(crate) role: Role,
    /// Value argument count for method calls, generic arity for types.
    pub(crate) arity: Option<usize>,
}

impl Want {
    /// A path to something that has members, as an import names one.
    pub(crate) const PATH: Self = Self::of(Role::Path);

    /// What is wanted as `role`, of any arity.
    pub(crate) const fn of(role: Role) -> Self {
        Self { role, arity: None }
    }

    /// The same name, as one that has what is named inside it.
    pub(crate) fn around(self) -> Self {
        Self { role: Role::Path, arity: self.arity.map(|_| 0) }
    }

    /// Whether what is named in `language` can be `one`: where a type is meant, a type of as many
    /// type parameters as `arity` says it has. A language without classes means its modules.
    pub(crate) fn fits(self, one: &Declaration, arity: &ArityMap, language: &Language) -> bool {
        let kind = one.syntax.kind;
        if self.role == Role::Method {
            return !one.syntax.signature.private && self.accepts(one);
        }
        let counts = self.arity.filter(|_| names_type(kind));
        self.role.fits(kind, language) && counts.is_none_or(|count| arity.of(one.id) == count)
    }

    /// Reject impossible calls before deciding whether overload resolution is required.
    pub(crate) fn accepts(self, method: &Declaration) -> bool {
        let signature = &method.syntax.signature;
        let params = signature.params.len();
        let Some(count) = self.arity else { return false };
        let fits = count == params || (signature.variadic && count >= params.saturating_sub(1));
        method.syntax.kind == Kind::Method && fits
    }

    /// Which of `nodes` of `units`, of one name, is meant: a type, or, with more `left` of the
    /// name, the one thing that is called so and has members of its own.
    pub(crate) fn pick(
        self,
        units: Units,
        nodes: &[DeclarationId],
        left: bool,
    ) -> Option<DeclarationId> {
        if self.role == Role::Type && !left {
            return nodes.first().copied();
        }
        let mut others = nodes.iter().filter(|id| !names_type(units.declaration(**id).syntax.kind));
        // What is in a type is of each one of it: by a name, only what is in the other is meant.
        let alone = |id: &&DeclarationId| {
            let parent = units.declaration(**id).syntax.parent;
            parent.is_none_or(|parent| !units.declaration(parent).syntax.kind.is_type())
        };
        let found = others.clone().find(alone).or_else(|| others.next());
        found.or_else(|| nodes.first()).copied()
    }
}

impl From<Occurrence<'_>> for Want {
    /// What `occurrence` is wanted as.
    fn from(occurrence: Occurrence) -> Self {
        Self { role: Role::of(occurrence.role()), arity: occurrence.arity() }
    }
}

/// What a name is wanted as, where it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// A value: a function, a variable, a constant.
    Value,
    /// A type, or what a path starts with.
    Type,
    /// A member of the type around it.
    Member,
    /// That, or a value when the type has no such member.
    Near,
    /// An unqualified call in a language with a separate method namespace.
    Method,
    /// A path to something that has members, as an import names one.
    Path,
}

impl Role {
    /// As what a name stands for where it is written: where it says nothing, as a path.
    pub(crate) const fn of(role: Option<reference::Role>) -> Self {
        match role {
            None => Self::Path,
            Some(reference::Role::Value | reference::Role::Selector) => Self::Value,
            Some(reference::Role::Type) => Self::Type,
            Some(reference::Role::Member) => Self::Member,
            Some(reference::Role::Method) => Self::Method,
            Some(reference::Role::MemberOrValue) => Self::Near,
        }
    }

    /// The space of the names it may be where a declaration may give them of its own: a value
    /// or a type. A member or a path is none.
    pub(crate) const fn space(self) -> Option<Space> {
        match self {
            Self::Value => Some(Space::Value),
            Self::Type => Some(Space::Type),
            Self::Path | Self::Member | Self::Near | Self::Method => None,
        }
    }

    /// Whether what is of `kind` can be named here, in `language`: where a type is wanted, a type,
    /// an alias, or a module where the language has no classes.
    pub(crate) fn fits(self, kind: Kind, language: &Language) -> bool {
        let module = kind == Kind::Module && language.definition.lacks("class");
        self != Self::Type || names_type(kind) || module
    }
}

/// Whether what is of `kind` names a type: a type, or an alias of one.
fn names_type(kind: Kind) -> bool {
    kind.is_type() || kind == Kind::TypeAlias
}
