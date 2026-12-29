//! The contract between a rule and Stopslop, `rule.wit`, as wit-bindgen makes it, and what its enums are
//! asked here: their words, as a spec writes them. A rule names its records `contract::code::Kind`.

use std::{fmt, str::FromStr};

pub use wit::opentyped::linter::{code, files, packages, process};
pub use wit::{Attribution, Finding, Guest, Request, export};

use self::{code::Kind, files::Level};

/// Made from `rule.wit`.
#[doc(hidden)]
pub mod wit {
    #![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

    // stopslop:allow once -- both ends of one contract name it, and neither may use the other
    wit_bindgen::generate!({
        path: "../../rule.wit",
        world: "opentyped:linter/component",
        generate_all,
        pub_export_macro: true,
        default_bindings_module: "sdk::contract::wit",
    });
}

impl Kind {
    /// Every one, in the order of the contract.
    pub const ALL: &[Self] = &[
        Self::File,
        Self::Module,
        Self::Class,
        Self::Struct,
        Self::Union,
        Self::Interface,
        Self::Trait,
        Self::Impl,
        Self::Enum,
        Self::EnumMember,
        Self::TypeAlias,
        Self::Function,
        Self::Method,
        Self::Field,
        Self::Constant,
        Self::Variable,
        Self::Macro,
    ];
}

/// As a spec writes it: `enum-member`.
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::File => "file",
            Self::Module => "module",
            Self::Class => "class",
            Self::Struct => "struct",
            Self::Union => "union",
            Self::Interface => "interface",
            Self::Trait => "trait",
            Self::Impl => "impl",
            Self::Enum => "enum",
            Self::EnumMember => "enum-member",
            Self::TypeAlias => "type-alias",
            Self::Function => "function",
            Self::Method => "method",
            Self::Field => "field",
            Self::Constant => "constant",
            Self::Variable => "variable",
            Self::Macro => "macro",
        })
    }
}

/// A word that is no kind is refused with every one there is.
impl FromStr for Kind {
    type Err = String;

    fn from_str(word: &str) -> Result<Self, String> {
        let kind = Self::ALL.iter().find(|kind| kind.to_string() == word).copied();
        kind.ok_or_else(|| {
            let all: Vec<String> = Self::ALL.iter().map(ToString::to_string).collect();
            format!("`{word}` is no kind: {}", all.join(", "))
        })
    }
}

/// As the spec writes it: `domain`.
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Std => "std",
            Self::External => "external",
            Self::Domain => "domain",
            Self::Entrypoint => "entrypoint",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;

    #[test]
    fn a_kind_is_written_as_a_spec_writes_it() {
        assert_eq!(Kind::EnumMember.to_string(), "enum-member");
        assert_eq!("type-alias".parse::<Kind>(), Ok(Kind::TypeAlias));
        let refused = "`structs` is no kind: file, module, class, struct, union, interface, trait, impl, \
            enum, enum-member, type-alias, function, method, field, constant, variable, macro";
        assert_eq!("structs".parse::<Kind>(), Err(refused.to_owned()));
    }
}
