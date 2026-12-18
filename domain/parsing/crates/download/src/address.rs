//! Where a file to fetch is on the network.

use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
    time::Duration,
};

use anyhow::{Context as _, Error, Result, ensure};

use hash::Sha256;

use crate::Cache;

/// The largest file worth fetching.
const LIMIT: u64 = 64 * 1024 * 1024;

/// How long a fetch may take.
const PATIENCE: Duration = Duration::from_mins(1);

/// Where a file to fetch is on the network: an `https://` URL.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address(String);

impl Address {
    /// What it answers now. It is the one place that asks the network.
    ///
    /// # Errors
    ///
    /// When it does not answer in time, or answers too much.
    pub fn fetch(&self) -> Result<Vec<u8>> {
        let request = ureq::get(&self.0).config().timeout_global(Some(PATIENCE)).build();
        let mut response = request.call().with_context(|| format!("downloading {self}"))?;
        let body = response.body_mut().with_config().limit(LIMIT);
        body.read_to_vec().with_context(|| format!("downloading {self}"))
    }

    /// What it answered as `sha256`: as `cache` keeps it, or fetched again, and kept, where it does
    /// not.
    ///
    /// # Errors
    ///
    /// When it is not kept and does not answer, or answers something else now.
    pub fn load(&self, sha256: Sha256, cache: &Cache) -> Result<Vec<u8>> {
        let missing = match cache.get(sha256) {
            Ok(bytes) => return Ok(bytes),
            Err(missing) => missing,
        };
        let bytes = self.fetch().with_context(|| format!("it is not kept here: {missing}"))?;
        let found = cache.keep(&bytes)?;
        ensure!(found == sha256, "{self} changed: expected sha256 {sha256}, found {found}");
        Ok(bytes)
    }
}

/// An `https://` URL.
impl FromStr for Address {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        ensure!(text.starts_with("https://"), "{text} is no https:// address");
        Ok(Self(text.to_owned()))
    }
}

/// As it is written.
impl Display for Address {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
