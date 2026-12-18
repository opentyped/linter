//! One name a function takes.

use super::WrittenType;

/// One name a function takes.
#[derive(Clone, Debug)]
pub struct Param {
    /// Its name or pattern.
    pub name: String,
    /// Its type, as written.
    pub written: Option<WrittenType>,
    /// The one type that is, by its name: of `&Wallet`, `Wallet`; of `Vec<Wallet>`, none.
    pub of: Option<String>,
}
