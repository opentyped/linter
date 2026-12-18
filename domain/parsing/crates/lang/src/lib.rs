//! Reads code of any language: a tree-sitter grammar, and a query that says what its syntax
//! means, make one unit of a file: its declarations, its code and what it names. What a name
//! refers to is for who has all files.

mod allow;
mod definition;
mod language;
mod lines;
mod name;
mod parser;
mod point;
mod reading;
mod span;
mod specifier;
mod unit;

pub use allow::{Allow, Reach};
pub use definition::{
    Anchor, Definition, Grammar, Home, Inheritance, ModuleSystem, Naming, Nesting, Packaging,
    Scope, Spelling, Typing,
};
pub use language::Language;
pub use lines::Lines;
pub use name::Name;
pub use parser::Parser;
pub use point::Point;
pub use span::Span;
pub use unit::{
    Declaration, DeclarationId, ExportMap, Given, Import, Include, Kind, LocalMap, Names, Numbered,
    Param, Piece, Reference, Shape, Signature, Sought, Space, Start, Test, Unit, WrittenType,
};
