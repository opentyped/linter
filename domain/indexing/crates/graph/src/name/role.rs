//! What the place a name is written in wants it to be.

use lang::{Kind, Language, Space};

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
    /// A path to something that has members, as an import names one.
    Path,
}

impl Role {
    /// As what is named is said to be: without a space, a path.
    pub(crate) const fn of(space: Option<Space>) -> Self {
        match space {
            None => Self::Path,
            Some(Space::Value) => Self::Value,
            Some(Space::Type) => Self::Type,
            Some(Space::Member) => Self::Member,
            Some(Space::Near) => Self::Near,
        }
    }

    /// The space of the names it may be, when it is no path.
    pub(crate) const fn space(self) -> Option<Space> {
        match self {
            Self::Path => None,
            Self::Value => Some(Space::Value),
            Self::Type => Some(Space::Type),
            Self::Member => Some(Space::Member),
            Self::Near => Some(Space::Near),
        }
    }

    /// Whether what is of `kind` can be named here, in `language`: where a type is wanted, a type,
    /// an alias, or a module where the language has no classes.
    pub(crate) fn fits(self, kind: Kind, language: &Language) -> bool {
        let module = kind == Kind::Module && language.lacks("class");
        self != Self::Type || kind.is_type() || kind == Kind::TypeAlias || module
    }
}
