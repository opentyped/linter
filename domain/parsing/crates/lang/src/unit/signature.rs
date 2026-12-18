//! What a declaration says beside its name.

use super::Param;

/// What a declaration says beside its name, as written.
#[derive(Clone, Debug, Default)]
pub struct Signature {
    /// What it takes, the receiver left out.
    pub params: Vec<Param>,
    /// What it returns, or the type of a field.
    pub returns: Option<String>,
    /// The one type that is, by its name: of `Wallet` or `Option<Wallet>`, `Wallet`.
    pub makes: Option<String>,
    /// The type it is a member of, wherever it is written.
    pub owner: Option<String>,
    /// What it is by declaring it: the trait of an `impl`, a class it extends.
    pub implements: Vec<String>,
}
