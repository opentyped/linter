//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod code;
mod excerpt;
mod languages;
mod module;
mod repository;
mod root;
pub mod runtime;

pub use code::{Code, File, Installation, Selection, Suite};
pub use excerpt::Excerpt;
pub use languages::{Builtins, Languages};
pub use module::{Address, Cache, Location, Pin, PinMap, Sha256};
pub use repository::{Entries, Entry, Repository};
pub use root::Root;
