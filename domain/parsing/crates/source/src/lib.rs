//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod cache;
mod code;
mod installed;
mod languages;
mod modules;
mod repository;
mod root;
mod tests;

pub use cache::{Cache, digest, is_remote};
pub use code::{Code, Parsed, Paths};
pub use installed::Installed;
pub use languages::{Languages, engine};
pub use modules::Modules;
pub use repository::{Files, Repository};
pub use root::{Excerpt, Root};
