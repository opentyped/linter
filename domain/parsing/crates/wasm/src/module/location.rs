//! Where a module is.

use std::fmt::{self, Display, Formatter};

use download::Address;
use relative_path::RelativePath;

/// Where a module is, as it is written.
#[derive(Debug)]
pub enum Location {
    /// A file, by its path from the root, or from `/`.
    File(String),
    /// What is at an address.
    Address(Address),
}

impl Location {
    /// Where `text` says a module is, said where this one is: an address or a path from `/` as it
    /// is, and any other path from the directory this is in.
    #[must_use]
    pub fn beside(&self, text: &str) -> Self {
        let written = self.to_string();
        let directory = RelativePath::new(&written).parent().map_or("", RelativePath::as_str);
        match Self::from(text) {
            Self::File(path) if !path.starts_with('/') && !directory.is_empty() => {
                Self::from(format!("{directory}/{path}").as_str())
            }
            alone => alone,
        }
    }
}

/// An address where it starts with `https://`, and else a file.
impl From<&str> for Location {
    fn from(text: &str) -> Self {
        text.parse().map_or_else(|_| Self::File(text.to_owned()), Self::Address)
    }
}

/// As it is written.
impl Display for Location {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::File(path) => f.write_str(path),
            Self::Address(address) => address.fmt(f),
        }
    }
}
