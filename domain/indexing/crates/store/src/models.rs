//! What is kept.

pub mod file;
pub mod job;
pub(crate) mod meaning;
pub mod mention;
pub mod note;
pub(crate) mod origin;
pub mod reach;
pub mod symbol;
pub mod usage;
pub(crate) mod word;

/// What a search came to, the first first: a symbol, and the file it is in.
pub(crate) type Hits = Vec<(u32, u32)>;
