//! Reads code of any language: a tree-sitter grammar, and a query that says what its syntax
//! means, make one unit of a file: its declarations, its code and what it names. What a name
//! refers to is for who has all files.

mod definition;
mod kind;
mod language;
mod lines;
mod parser;
mod path;
mod point;
mod reading;
mod shape;
mod span;
mod specifier;
mod suppression;
mod unit;

pub use definition::{
    Bare, Definition, Grammar, Here, Inheritance, ModuleSystem, Naming, Outer, Packaging, Root,
    Scope, Typing,
};
pub use kind::Kind;
pub use language::Language;
pub use lines::Lines;
pub use parser::Parser;
pub use path::Path;
pub use point::Point;
pub use shape::Shape;
pub use span::Span;
pub use suppression::{Reach, Suppression};
pub use unit::{
    Declaration, DeclarationId, ExportMap, Given, Import, Include, LocalMap, Names, Numbered,
    Param, Piece, Reference, Signature, Sought, Space, Start, Test, Unit, WrittenType,
};
