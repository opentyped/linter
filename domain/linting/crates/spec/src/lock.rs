use std::{
    collections::{BTreeMap, btree_map::Iter},
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Context as _, Error};
use hash::Sha256;
use serde::{Deserialize, Serialize};

use crate::stored::Stored;

/// `stopslop.lock`: what a spec pins: its own SHA-256, and that of what each URL it names answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    spec: Sha256,
    #[serde(default, rename = "modules")]
    digests: DigestMap,
}

impl Lock {
    /// That of a spec of SHA-256 `spec`, whose URLs answered `digests`.
    #[must_use]
    pub fn new(spec: Sha256, digests: DigestMap) -> Self {
        Self { spec, digests }
    }

    /// The SHA-256 of the spec.
    #[must_use]
    pub fn spec(&self) -> Sha256 {
        self.spec
    }

    /// The SHA-256 of what each URL answered.
    #[must_use]
    pub fn digests(&self) -> &DigestMap {
        &self.digests
    }
}

impl Stored for Lock {
    const FILE: &'static str = ".stopslop/stopslop.lock";
}

/// One is read from its TOML.
impl FromStr for Lock {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        toml::from_str(text).context("stopslop.lock does not read: run `stopslop lock`")
    }
}

/// Its text: TOML, under a line that says what writes it.
impl Display for Lock {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        // A SHA-256 and a map of them are always TOML.
        let Ok(toml) = toml::to_string(self) else { return Err(fmt::Error) };
        write!(f, "# Written by `stopslop lock`.\n{toml}")
    }
}

/// The `modules` of a lock: the SHA-256 of what each URL answered, by URL, in the order of the URLs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DigestMap(BTreeMap<String, Sha256>);

impl DigestMap {
    /// The SHA-256 of what `url` answered.
    #[must_use]
    pub fn get(&self, url: &str) -> Option<Sha256> {
        self.0.get(url).copied()
    }

    /// Has `url` answer `digest`, unless it has one already.
    pub fn keep(&mut self, url: &str, digest: Sha256) {
        self.0.entry(url.to_owned()).or_insert(digest);
    }

    /// Each URL and its SHA-256, in the order of the URLs.
    pub fn iter(&self) -> Iter<'_, String, Sha256> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a DigestMap {
    type Item = (&'a String, &'a Sha256);
    type IntoIter = Iter<'a, String, Sha256>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::Lock;

    #[test]
    fn a_lock_is_written_as_it_is_read() -> anyhow::Result<()> {
        let digest = "0".repeat(64);
        let text = format!(
            "# Written by `stopslop lock`.\nspec = \"{digest}\"\n\n[modules]\n\"https://a.b/c.wasm\" = \"{digest}\"\n"
        );
        let lock: Lock = text.parse()?;
        assert_eq!((lock.to_string(), lock.digests().iter().count()), (text, 1));
        let refused = "spec = \"0\"".parse::<Lock>().err().map(|error| error.to_string());
        assert_eq!(refused.as_deref(), Some("stopslop.lock does not read: run `stopslop lock`"));
        Ok(())
    }

    #[test]
    fn a_digest_in_capitals_does_not_read() -> anyhow::Result<()> {
        let (upper, lower) = ("A".repeat(64), "a".repeat(64));
        let module = |digest: &str| {
            format!("spec = \"{lower}\"\n[modules]\n\"https://a.b/c.wasm\" = \"{digest}\"\n")
        };
        for text in [format!("spec = \"{upper}\"\n"), module(&upper)] {
            let refused = text.parse::<Lock>().err().map(|error| error.to_string());
            assert_eq!(
                refused.as_deref(),
                Some("stopslop.lock does not read: run `stopslop lock`"),
                "{text}"
            );
        }
        module(&lower).parse::<Lock>()?;
        Ok(())
    }
}
