//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod code;
mod installed;
mod languages;
mod module;
mod repository;
mod root;
pub mod runtime;
mod tests;

pub use code::{Code, Parsed, Paths};
pub use installed::Installed;
pub use languages::{Builtins, Languages};
pub use module::{Address, Cache, Location, Pin, PinMap, Sha256, Store};
pub use repository::{Files, Repository};
pub use root::{Excerpt, Root};
