//! What is kept.

pub(crate) mod meaning;
pub mod note;
pub(crate) mod word;

/// What a search came to, the first first: a declaration, and the file it is in.
pub(crate) type Hits = Vec<(crate::code::Id, u32)>;
