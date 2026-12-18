//! Words in names: splitting them, their case, and whether a text says a word.

mod case;
pub mod path;
mod says;

pub use case::{Case, is_letter, split};
pub use says::says;
