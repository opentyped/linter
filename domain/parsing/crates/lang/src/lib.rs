//! Reads code of any language: a tree-sitter grammar, and a query that says what its syntax
//! means, make one unit of a file: its declarations, its code and what it names. What a name
//! refers to is for who has all files.

pub mod definition;
mod language;
mod name;
mod parser;
mod reading;
pub mod text;
pub mod unit;

pub use definition::Definition;
pub use language::Language;
pub use name::Name;
pub use parser::Parser;
pub use unit::{
    Comment, Include, Unit,
    declaration::{Declaration, DeclarationId},
    import::Import,
    piece::Piece,
    reference::Reference,
};
