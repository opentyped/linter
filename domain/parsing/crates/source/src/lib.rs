//! Gets a codebase and reads all of it: which files there are, what reads them, and what each
//! says by itself. What they say of one another is for who links them.

mod builtins;
mod code;
mod embedded;
mod excerpt;
mod languages;
mod repository;
mod root;

pub use builtins::Builtins;
pub use code::{Code, File, Installation, Selection, Suite};
pub use excerpt::Excerpt;
pub use hash::Sha256 as Revision;
pub use languages::Languages;
pub use repository::{Entries, Entry, Repository};
pub use root::{Root, read_error, read_source};
