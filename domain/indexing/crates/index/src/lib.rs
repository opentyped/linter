//! What is known of a codebase, kept as its code is. It takes nothing but the code: whoever asks
//! finds what is there now. What can be asked of it is the same for who types it and for an agent.

pub mod answer;
mod embedding;
mod fingerprint;
mod index;
mod lock;
mod lookup;
mod navigation;
pub use navigation::{Navigation, Navigator, Page as CodePage};
mod question;
mod storage;
mod watcher;

pub use index::Index;
pub use question::Question;
pub use watcher::Watcher;
