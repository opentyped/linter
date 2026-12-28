//! The catalog of a release: its rules and languages.

mod entry;
mod example;
mod subject;

pub use entry::{Entry, Kind};
pub use example::Example;
pub use subject::Subject;

use std::{
    collections::{BTreeMap, BTreeSet},
    str::FromStr,
};

use anyhow::{Context as _, Error, Result, ensure};
use lang::Definition;
use serde::Deserialize;
use spec::{Address, DigestMap};

fn duplicate(name: &str) -> error::Error {
    error::Kind::AlreadyExists.message(format!("stopslop.spec has `{name}` already"))
}

/// Check the new declarations against one another using their embedded names.
fn new_languages<'a>(added: &[&'a Entry]) -> Result<BTreeMap<&'a str, &'a str>> {
    let mut urls = BTreeMap::new();
    for entry in added {
        let Kind::Language(definition) = &entry.kind else { continue };
        let name = definition.name.as_str();
        ensure!(urls.insert(name, entry.url.as_str()).is_none(), duplicate(name));
    }
    Ok(urls)
}

/// Only earlier declarations need a local file or a pin from the existing lock.
pub(crate) fn validate_languages(
    added: &[&Entry],
    languages: &[Address],
    load: impl Fn(&str) -> Result<Definition>,
) -> Result<()> {
    let new = new_languages(added)?;
    if !new.is_empty() {
        let urls: BTreeSet<_> = new.values().copied().collect();
        for url in languages.iter().map(Address::as_str).filter(|url| !urls.contains(url)) {
            let name = load(url)?.name;
            ensure!(!new.contains_key(name.as_str()), duplicate(&name));
        }
    }
    Ok(())
}

/// All there is in a release: its rules and languages.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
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
        Self::own()?.context(error::Kind::FailedPrecondition.message(
            "this program was built by hand, and knows no release: \
             https://github.com/opentyped/stopslop/releases has those that do",
        ))
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When it has none.
    pub fn get(&self, name: &str) -> Result<&Entry> {
        let entry = self.entries.iter().find(|entry| entry.name == name);
        entry.with_context(|| {
            error::Kind::NotFound.message(format!("no rule or language is called `{name}`"))
        })
    }

    /// The SHA-256 of each it was released with, by its URL.
    #[must_use]
    pub fn digests(&self) -> DigestMap {
        let mut digests = DigestMap::default();
        for entry in &self.entries {
            if let Some(sha256) = &entry.sha256 {
                digests.keep(&entry.url, *sha256);
            }
        }
        digests
    }
}

/// One is read from its JSON; each language's definition is read with it.
impl FromStr for Catalog {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        serde_json::from_str(text).context("is no catalog")
    }
}

#[cfg(test)]
mod tests {
    use super::Catalog;

    #[test]
    fn a_definition_that_does_not_read_is_named() {
        let entry = r#"{ "name": "pascal", "subject": "language", "definition": "[", "url": "https://x.y/p" }"#;
        let text = format!(r#"{{ "version": "v1", "entries": [{entry}] }}"#);
        let refused = text.parse::<Catalog>().err().map(|error| format!("{error:#}"));
        assert!(refused.is_some_and(|said| said.starts_with("is no catalog: pascal: ")));
    }
}
