//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod address;
mod cache;
mod code;
mod excerpt;
mod languages;
mod module;
mod repository;
mod root;
pub mod runtime;
mod sha256;

pub use address::Address;
pub use cache::Cache;
pub use code::{Code, File, Installation, Selection, Suite};
pub use excerpt::Excerpt;
pub use languages::{Builtins, Languages};
pub use module::{Location, Pin, PinMap};
pub use repository::{Entries, Entry, Repository};
pub use root::Root;
pub use sha256::Sha256;
