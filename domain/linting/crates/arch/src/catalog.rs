//! The catalog of a release: its rules and languages.

mod entry;
mod example;
mod release;
mod subject;

pub use entry::{Entry, Kind};
pub use example::Example;
pub use subject::Subject;

use std::str::FromStr;

use anyhow::{Context as _, Error, Result};
use spec::DigestMap;

use release::REFUSED;

/// All there is in a release: its rules and languages.
#[derive(Debug)]
pub struct Catalog {
    /// The release: `v0.1.4`.
    pub version: String,
    /// As the release lists them: by subject, and then by name.
    pub entries: Vec<Entry>,
}

impl Catalog {
    /// That of the release this program is of; one that was built by hand is of none.
    ///
    /// # Errors
    ///
    /// Never, when the release was made as it is tested.
    pub fn own() -> Result<Option<Self>> {
        let text = include_str!(concat!(env!("OUT_DIR"), "/catalog.json"));
        if text.is_empty() { Ok(None) } else { text.parse().map(Some) }
    }

    /// The same, where there has to be one.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn released() -> Result<Self> {
        Self::own()?.context(
            "this program was built by hand, and knows no release: \
             https://github.com/opentyped/linter/releases has those that do",
        )
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When it has none.
    pub fn get(&self, name: &str) -> Result<&Entry> {
        let entry = self.entries.iter().find(|entry| entry.name == name);
        entry.with_context(|| format!("no rule or language is called `{name}`"))
    }

    /// The SHA-256 of each it was released with, by its URL.
    #[must_use]
    pub fn digests(&self) -> DigestMap {
        let mut digests = DigestMap::default();
        for entry in &self.entries {
            if let Some(sha256) = &entry.sha256 {
                digests.keep(&entry.url, sha256.clone());
            }
        }
        digests
    }
}

/// One is read from its JSON; each language's definition is read with it.
impl FromStr for Catalog {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let release::Release { version, entries } = serde_json::from_str(text).context(REFUSED)?;
        let entries = entries.into_iter().map(Entry::try_from).collect::<Result<_>>()?;
        Ok(Self { version, entries })
    }
}
