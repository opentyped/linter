//! From which of the types it extends a type has names.

use serde::Deserialize;

use crate::Kind;

/// From which of the types it extends a type has names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Inheritance {
    /// None.
    #[default]
    Nothing,
    /// Each.
    All,
    /// A class the first, and a struct none: the others are interfaces. An interface each.
    First,
}

impl Inheritance {
    /// Those of `all`, what something of `kind` extends, that it has names from.
    #[must_use]
    pub fn of<T>(self, kind: Kind, all: &[T]) -> &[T] {
        match (self, kind) {
            (Self::Nothing, _) | (Self::First, Kind::Struct | Kind::Enum) => &[],
            (Self::First, Kind::Class) => &all[..all.len().min(1)],
            _ => all,
        }
    }
}
