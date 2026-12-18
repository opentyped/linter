//! Words in names: splitting them, their case, and globs over them.

mod case;
mod glob;
pub mod path;

pub use case::{Case, is_letter, split};
pub use glob::{matches, reaches, says};
