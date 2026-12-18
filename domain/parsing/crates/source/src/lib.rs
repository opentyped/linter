//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod code;
mod installed;
mod languages;
mod module;
mod modules;
mod repository;
mod root;
mod tests;

pub use code::{Code, Parsed, Paths};
pub use installed::Installed;
pub use languages::{Languages, engine};
pub use module::{Address, Cache, Sha256, Store};
pub use modules::Modules;
pub use repository::{Files, Repository};
pub use root::{Excerpt, Root};
