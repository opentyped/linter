//! A text that is no SHA-256.

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use hex::FromHexError;

/// A text that is no SHA-256: not 64 hex digits.
#[derive(Debug)]
pub struct Malformed {
    /// The text.
    text: String,
    /// Why it is none.
    cause: FromHexError,
}

impl Malformed {
    /// That `text` is none, as `cause` says.
    pub(crate) fn new(text: &str, cause: FromHexError) -> Self {
        Self { text: text.to_owned(), cause }
    }
}

/// The text, as it was given.
impl Display for Malformed {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "`{}` is no SHA-256", self.text)
    }
}

/// Why the digits are none.
impl Error for Malformed {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}
