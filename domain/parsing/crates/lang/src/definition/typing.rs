//! What types are called.

use serde::Deserialize;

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
