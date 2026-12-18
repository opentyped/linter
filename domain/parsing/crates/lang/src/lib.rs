//! Reads code of any language: a tree-sitter grammar, and a query that says what its syntax
//! means, make one tree of declarations, code and names. What a name refers to is for who has
//! all files.

mod allow;
mod clause;
mod definition;
mod extract;
mod kind;
mod language;
mod lines;
mod name;
mod node;
mod outline;
mod parser;
mod reader;
mod shape;
mod specifier;
mod suppression;
mod typed;

pub use definition::{
    Bare, Definition, Grammar, Here, Inheritance, ModuleSystem, Naming, Outer, Packaging, Root,
    Scope, Typing,
};
pub use extract::Extract;
pub use kind::Kind;
pub use language::{Language, Space};
pub use lines::Lines;
pub use name::{Binding, Gives, Named, Names, Path, Stand};
pub use node::{Declaration, Param, Signature, Span, Syntax};
pub use parser::Parser;
pub use shape::Shape;
pub use suppression::{Reach, Suppression};
pub use typed::{Part, Typed, Types};
