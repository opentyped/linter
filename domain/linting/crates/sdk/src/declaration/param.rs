use super::Symbol;
use crate::contract::opentyped::linter::code;

/// One thing a function takes, its receiver aside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    /// Its name.
    pub name: String,
    /// Its type, as written.
    pub type_: Option<String>,
    /// The type of the project it is one of, by value or by reference: of `&Wallet`, not of `Vec<Wallet>`.
    pub of: Option<Symbol>,
    /// Whether its type is written, and nothing in it is of the project. When it is not, it may be, or is not
    /// known to be.
    pub outside: bool,
}

impl From<code::Param> for Param {
    fn from(param: code::Param) -> Self {
        let code::Param { name, type_, of, outside } = param;
        Self { name, type_, of: of.map(Symbol::from), outside }
    }
}
