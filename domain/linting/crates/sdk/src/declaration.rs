//! Something declared.

use std::sync::LazyLock;

use word::Case;

use crate::bindings::opentyped::linter::code::{self, Declaration, Kind};

impl Declaration {
    /// What is directly in it, and, of a type, what is written for it elsewhere: an `impl` and its methods, a
    /// method with a receiver.
    #[must_use]
    pub fn members(&self) -> Vec<Self> {
        code::members(self.id)
    }
}

/// The kinds, by their names.
macro_rules! kinds {
    ($($kind:ident),* $(,)?) => {
        impl Kind {
            /// Every one.
            pub const ALL: &[Self] = &[$(Self::$kind),*];

            /// What it is called in a spec: `enum-member`.
            #[must_use]
            pub fn word(self) -> &'static str {
                static WORDS: LazyLock<Vec<String>> =
                    LazyLock::new(|| [$(stringify!($kind)),*].map(|it| Case::Kebab.of(it)).into());
                match self { $(Self::$kind => &WORDS[Self::$kind as usize]),* }
            }
        }
    };
}

// In the order of the contract.
kinds! {
    File, Module, Class, Struct, Union, Interface, Trait, Impl, Enum, EnumMember, TypeAlias,
    Function, Method, Field, Constant, Variable, Macro,
}
