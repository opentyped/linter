//! What is known of a codebase, kept as its code is. It takes nothing but the code: whoever asks
//! finds what is there now. What can be asked of it is the same for who types it and for an agent.

pub mod answer;
mod debounce;
mod embedding;
mod fingerprint;
mod index;
mod location;
mod lock;
mod question;
mod subject;
mod watcher;

pub use index::Index;
pub use question::Question;
pub use watcher::Watcher;
