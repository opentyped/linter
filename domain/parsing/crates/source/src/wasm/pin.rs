//! A module, with what it must be; and what a lock says each must be.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result, ensure};

use super::Location;
use crate::{Address, Cache, Root, Sha256};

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

    /// Its bytes: a file's from under `root`, and what is at an address as `cache` keeps it.
    ///
    /// # Errors
    ///
    /// When they cannot be had, or are not what they must be.
    pub fn load(&self, root: &Root, cache: &Cache) -> Result<Vec<u8>> {
        let (path, sha256) = match self {
            Self::File { path, sha256 } => (path, sha256),
            Self::Address { address, sha256 } => return address.load(*sha256, cache),
        };
        let bytes = root.read(path)?;
        if let Some(given) = sha256 {
            let found = Sha256::of(&bytes);
            ensure!(*given == found, "{path} is not {given}, but {found}");
        }
        Ok(bytes)
    }
}

/// The SHA-256 each address must have, as a lock says.
#[derive(Clone, Debug, Default)]
pub struct PinMap(BTreeMap<Address, Sha256>);

impl PinMap {
    /// The module at `location`: one at an address as it is locked.
    ///
    /// # Errors
    ///
    /// When it is at an address that is not locked.
    pub fn pin(&self, location: Location) -> Result<Pin> {
        Ok(match location {
            Location::File(path) => Pin::File { path, sha256: None },
            Location::Address(address) => {
                let sha256 = self.0.get(&address);
                let sha256 = *sha256.with_context(|| format!("{address} is not locked"))?;
                Pin::Address { address, sha256 }
            }
        })
    }
}

/// Each address with what it must be.
impl FromIterator<(Address, Sha256)> for PinMap {
    fn from_iter<T: IntoIterator<Item = (Address, Sha256)>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
