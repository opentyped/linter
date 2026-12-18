//! What a question is about: the words of each declaration, and what its text means.

mod digest;
mod digests;
mod document;
mod embeddings;
mod encoder;
mod fusion;
mod postings;
mod terms;
mod texts;

use digest::Digest;
pub(crate) use digests::DigestMap;
pub use document::Document;
pub(crate) use embeddings::Embeddings;
pub use encoder::Encoder;
pub(crate) use fusion::Fusion;
pub(crate) use postings::Postings;
use terms::Terms;
pub(crate) use texts::TextMap;
