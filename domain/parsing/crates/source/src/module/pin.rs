//! A module, with what it must be.

use anyhow::{Result, ensure};

use super::{Address, Location, Sha256, Store};
use crate::Root;

/// A module, with the SHA-256 it must have.
#[derive(Clone, Debug)]
pub enum Pin {
    /// A file, by its path from the root or from `/`, which has to be `sha256` where that is given.
    File {
        /// Its path.
        path: String,
        /// What it must be, if anything.
        sha256: Option<Sha256>,
    },
    /// What is at an address, which has to be `sha256`.
    Address {
        /// Where it is.
        address: Address,
        /// What it must be.
        sha256: Sha256,
    },
}

impl Pin {
    /// The module at `location`, which has to be `sha256`; none at an address without one.
    #[must_use]
    pub fn new(location: Location, sha256: Option<Sha256>) -> Option<Self> {
        match (location, sha256) {
            (Location::File(path), sha256) => Some(Self::File { path, sha256 }),
            (Location::Address(address), Some(sha256)) => Some(Self::Address { address, sha256 }),
            (Location::Address(_), None) => None,
        }
    }

    /// Its bytes: a file's from under `root`, and what is at an address as `store` keeps it.
    ///
    /// # Errors
    ///
    /// When they cannot be had, or are not what they must be.
    pub fn load(&self, root: &Root, store: &Store) -> Result<Vec<u8>> {
        let (path, sha256) = match self {
            Self::File { path, sha256 } => (path, sha256),
            Self::Address { address, sha256 } => return address.load(*sha256, store),
        };
        let bytes = root.read(path)?;
        if let Some(given) = sha256 {
            let found = Sha256::of(&bytes);
            ensure!(*given == found, "{path} is not {given}, but {found}");
        }
        Ok(bytes)
    }
}
