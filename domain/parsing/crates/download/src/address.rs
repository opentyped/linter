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
        let mut response = request
            .call()
            .map_err(download_error)
            .with_context(|| format!("downloading {self}"))?;
        let body = response.body_mut().with_config().limit(LIMIT);
        body.read_to_vec().map_err(download_error).with_context(|| format!("downloading {self}"))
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
        self.keep(sha256, bytes, cache)
    }

    /// `bytes`, which it answered, kept in `cache` when they are `sha256`, and only then.
    fn keep(&self, sha256: Sha256, bytes: Vec<u8>, cache: &Cache) -> Result<Vec<u8>> {
        sha256.check(&bytes).with_context(|| format!("{self} changed"))?;
        cache.keep(&bytes)?;
        Ok(bytes)
    }
}

fn download_error(cause: ureq::Error) -> Error {
    use error::Kind;
    use ureq::Error::{BodyExceedsLimit, StatusCode, Timeout};
    let (kind, message) = match cause {
        StatusCode(401 | 403) => (Kind::PermissionDenied, "access to the download was denied"),
        StatusCode(404 | 410) => (Kind::NotFound, "download not found"),
        StatusCode(408 | 504) | Timeout(_) => (Kind::DeadlineExceeded, "download timed out"),
        StatusCode(429) => (Kind::ResourceExhausted, "download rate limit reached"),
        BodyExceedsLimit(_) => (Kind::ResourceExhausted, "download exceeds the size limit"),
        _ => (Kind::Unavailable, "download failed. Check network access and retry."),
    };
    Error::new(cause).context(kind.message(message))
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

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use anyhow::Result;
    use hash::Sha256;

    use super::Address;
    use crate::Cache;

    #[test]
    fn download_failures_keep_the_driver_private() {
        use error::{Error, Kind};
        use ureq::Error::{BodyExceedsLimit, HostNotFound, StatusCode};
        for (cause, expected) in [
            (StatusCode(403), Kind::PermissionDenied),
            (StatusCode(404), Kind::NotFound),
            (StatusCode(504), Kind::DeadlineExceeded),
            (StatusCode(429), Kind::ResourceExhausted),
            (BodyExceedsLimit(1), Kind::ResourceExhausted),
            (HostNotFound, Kind::Unavailable),
        ] {
            let failure = Error::from(super::download_error(cause).context("private-url"));
            assert_eq!(failure.kind, expected);
            assert!(!failure.message.contains("private"));
        }
    }

    /// What an address answers that is not the SHA-256 asked is refused, and not kept; what is, is kept.
    #[test]
    fn keeps_only_what_was_asked() -> Result<()> {
        let cache = Cache::at(env::temp_dir().join(format!("download-{}", process::id())));
        let address: Address = "https://example.com/module.wasm".parse()?;
        let (asked, answered) = (Sha256::of(b"asked"), Sha256::of(b"answered"));
        let refused = address.keep(asked, b"answered".to_vec(), &cache).err();
        let told = format!("{address} changed: expected sha256 {asked}, found {answered}");
        assert_eq!(refused.map(|error| format!("{error:#}")), Some(told));
        assert!(!cache.has(answered));
        assert_eq!(address.keep(answered, b"answered".to_vec(), &cache)?, b"answered");
        assert!(cache.has(answered));
        fs::remove_dir_all(cache.directory())?;
        Ok(())
    }
}
