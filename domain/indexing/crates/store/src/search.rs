//! What a question is about: the words of each declaration, and what its text means.

mod embeddings;
mod encoder;
mod fusion;
mod postings;
mod texts;

pub(crate) use embeddings::Embeddings;
pub use encoder::Encoder;
pub(crate) use fusion::Fusion;
pub(crate) use postings::Postings;
pub(crate) use texts::TextMap;
