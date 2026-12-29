//! What a name in code may be besides what is imported by it.

use serde::Deserialize;

use crate::unit::declaration::Kind;

/// What a name in code may be besides what is imported by it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// From which of those it extends a type has what comes before what is outside it. The file's
    /// word is `inherited`.
    #[serde(default, rename = "inherited")]
    pub inheritance: Inheritance,
    /// What a module called `a.b` has of `a`. The file's word is `around`.
    #[serde(default, rename = "around")]
    pub nesting: Nesting,
    /// Whether what is imported with everything of something hides what is beside the file.
    #[serde(default)]
    pub hides: bool,
    /// Whether one type may be written in parts, in several files.
    #[serde(default)]
    pub parts: bool,
    /// Whether a selector on a parameter names a method of its declared type.
    #[serde(default)]
    pub parameter_methods: bool,
    /// Type argument delimiters when a call like `F[T]()` can also mean indexing.
    pub type_arguments: Option<[char; 2]>,
    /// The imported decorator that marks signatures of a following implementation.
    overload: Option<Overload>,
    /// What types are called.
    #[serde(default)]
    pub types: Typing,
}

impl Scope {
    /// The signature decorator, only in files that can supply implementations.
    #[must_use]
    pub fn overload(&self, path: &str) -> Option<&Overload> {
        let rule = self.overload.as_ref()?;
        let extension = std::path::Path::new(path).extension()?;
        (extension == rule.extension.as_str()).then_some(rule)
    }
}

/// A signature decorator and where it applies.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overload {
    /// The extension of implementation files.
    pub extension: String,
    /// The module that supplies the decorator.
    pub module: String,
    /// The name it exports.
    pub name: String,
}

/// From which of the types it extends a type has names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Inheritance {
    /// None.
    #[default]
    Nothing,
    /// Each.
    All,
    /// A class the first, and a struct or an enum none: the others are interfaces. An interface
    /// each.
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

/// What a module written inside another has of it: `a.b` of `a`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nesting {
    /// What it says: only what is in a module it is written in.
    #[default]
    Said,
    /// Nothing: it is another, and not in that.
    Nothing,
    /// All of it, before what is imported.
    All,
}

/// What types are called.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Typing {
    /// Whether `Wallet<T>` is another thing than `Wallet`.
    #[serde(default)]
    pub arity: bool,
    /// Whether a method called as its type is what makes it, and nothing that is named.
    #[serde(default)]
    pub makes: bool,
    /// Whether a name may mean the type of what is called so, too.
    #[serde(default)]
    pub either: bool,
}
