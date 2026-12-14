//! The words every language is described in.

use std::{fmt, str::FromStr};

use serde::{Serialize, Serializer};

/// Declares an enum whose variants each have one word, as queries and specs write it.
macro_rules! words {
    ($(#[$meta:meta])* $name:ident { $($(#[$of:meta])* $variant:ident $word:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($(#[$of])* $variant),* }

        impl $name {
            /// Every one.
            pub const ALL: &[Self] = &[$(Self::$variant),*];

            /// Its word.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $word),* }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = ();

            fn from_str(text: &str) -> Result<Self, ()> {
                Self::ALL.iter().copied().find(|one| one.as_str() == text).ok_or(())
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }
    };
}

macro_rules! kinds {
    ($($words:tt)*) => {
        words! {
            /// What something declared is.
            #[derive(Default)]
            #[allow(missing_docs, reason = "each is its own name")]
            Kind { #[default] $($words)* }
        }
    };
}

macro_rules! shapes {
    ($($words:tt)*) => {
        words! {
            /// What code inside a declaration is. `wit/rule.wit` says what each one means.
            #[allow(missing_docs, reason = "each is its own name")]
            Shape { $($words)* }
        }
    };
}

contract::kinds!(kinds);
contract::shapes!(shapes);

impl Kind {
    /// Whether it is a type that can have members.
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Struct | Self::Union | Self::Interface | Self::Trait | Self::Enum
        )
    }
}
