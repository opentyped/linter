//! Bytes that are not the SHA-256 they must be.

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

/// Bytes that are not the SHA-256 they must be: what was expected, and what they are, each in hex.
#[derive(Debug)]
pub struct Mismatch {
    /// What they must be.
    expected: String,
    /// What they are.
    found: String,
}

impl Mismatch {
    /// That bytes which must be `expected` are `found`.
    pub(crate) fn new(expected: String, found: String) -> Self {
        Self { expected, found }
    }
}

/// Both, as `sha256sum` writes them.
impl Display for Mismatch {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "expected sha256 {}, found {}", self.expected, self.found)
    }
}

impl Error for Mismatch {}
