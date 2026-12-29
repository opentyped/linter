//! Keep a repository indexed for command-line search and paged code navigation.

mod annotations;
mod embedding;
mod fingerprint;
mod index;
mod lock;
mod lookup;
mod navigation;
pub mod search;
mod storage;
mod watcher;

pub use embedding::Embeddings;
pub use index::Index;
pub use navigation::{Navigation, Navigator, Page as CodePage};
pub use watcher::Watcher;
