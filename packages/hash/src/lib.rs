//! Digests of bytes, beside the standard library's `hash`: the SHA-256 of some bytes, kept as a
//! value, written in lower-case hex and read back, and bytes checked against it.

mod malformed;
mod mismatch;
mod sha256;

pub use malformed::Malformed;
pub use mismatch::Mismatch;
pub use sha256::Sha256;
