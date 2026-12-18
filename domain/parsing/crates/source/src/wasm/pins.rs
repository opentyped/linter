//! What each address a lock names must be.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result};

use super::{Location, Pin};
use crate::{Address, Sha256};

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
