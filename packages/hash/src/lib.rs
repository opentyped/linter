//! Compute SHA-256 digests, read and write them in hex, and check bytes against them.
//!
//! ```
//! use hash::Sha256;
//!
//! let saved = Sha256::of(b"version = 1\n").to_string();
//! let expected: Sha256 = saved.parse().unwrap();
//! assert!(expected.check(b"version = 1\n").is_ok());
//! assert!(expected.check(b"version = 2\n").is_err());
//! ```

mod malformed;
mod mismatch;
mod sha256;

pub use malformed::Malformed;
pub use mismatch::Mismatch;
pub use sha256::Sha256;
