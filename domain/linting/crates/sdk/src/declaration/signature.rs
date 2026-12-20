use super::{Id, Param};
use crate::{Symbol, reference::Resolution};

/// What a declaration says beside its name: what it takes and gives, what it is a member of and implements,
/// and its attributes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    /// What it takes.
    pub params: Vec<Param>,
    /// What it returns, or the type of a field.
    pub returns: Option<String>,
    /// The type of the project it returns one of, or one or nothing, or one or an error.
    pub makes: Option<Symbol>,
    /// The type of the project it is a member of, wherever it is written: the one around it, the one its `impl`
    /// is for, its receiver's.
    pub owner: Option<Id>,
    /// What it is by declaring it, as written: the trait of an `impl`, a class it extends.
    pub implements: Vec<String>,
    /// What the type it is written for resolves to: of an `impl`, the type its name says; of a method
    /// written outside its type, its receiver's.
    pub receiver: Option<Resolution>,
    /// Of an `impl`, what each of `implements` resolves to, in its order.
    pub implemented: Vec<Resolution>,
    /// Its attributes, as written: `deprecated(since = "1")`.
    pub attributes: Vec<String>,
}
