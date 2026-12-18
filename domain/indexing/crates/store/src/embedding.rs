//! What the text of each declaration means: a vector a model makes of it, kept by the digest of the text.

mod digest;
mod digests;
mod encoder;
mod texts;
mod vectors;

use digest::Digest;
pub(crate) use digests::DigestMap;
pub use encoder::Encoder;
pub(crate) use texts::TextMap;
pub(crate) use vectors::Vectors;
