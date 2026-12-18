//! Digests of bytes, beside the standard library's `hash`: the SHA-256 of some bytes, kept as a
//! value, written in lower-case hex and read back.

mod malformed;
mod sha256;

pub use malformed::Malformed;
pub use sha256::Sha256;
