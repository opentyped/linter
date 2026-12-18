//! What is known of a codebase, kept as its code is. It takes nothing but the code: whoever asks
//! finds what is there now. What can be asked of it is the same for who types it and for an agent.

mod answer;
mod debounce;
mod embedding;
mod explore;
mod fingerprint;
mod found;
mod index;
mod location;
mod lock;
mod query;
mod reader;
mod says;
mod watcher;

pub use found::Found;
pub use index::Index;
pub use query::Query;
pub use watcher::Watcher;
