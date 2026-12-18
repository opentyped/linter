//! What a declaration is, in the word queries and specs write it with.

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, IntoStaticStr, VariantArray};

/// What something declared is.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Display,
    EnumString,
    IntoStaticStr,
    VariantArray,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
#[expect(missing_docs, reason = "each is its own name")]
pub enum Kind {
    #[default]
    File,
    Module,
    Class,
    Struct,
    Union,
    Interface,
    Trait,
    Impl,
    Enum,
    EnumMember,
    TypeAlias,
    Function,
    Method,
    Field,
    Constant,
    Variable,
    Macro,
}

impl Kind {
    /// Whether it is a type that can have members.
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Struct | Self::Union | Self::Interface | Self::Trait | Self::Enum
        )
    }

    /// Whether it can be called: who writes its name in a call may call it.
    #[must_use]
    pub const fn is_callable(self) -> bool {
        matches!(self, Self::Function | Self::Method)
    }

    /// Whether it is a part of what holds it: a field of a type, a member of an enum.
    #[must_use]
    pub const fn is_member(self) -> bool {
        matches!(self, Self::Field | Self::EnumMember)
    }
}
