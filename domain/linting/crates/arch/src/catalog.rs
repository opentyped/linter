//! The catalog of a release: its rules and languages.

mod entry;
mod example;
mod subject;

pub use entry::{Entry, Kind};
pub use example::Example;
pub use subject::Subject;

use std::{collections::BTreeSet, str::FromStr};

use anyhow::{Context as _, Error, Result, ensure};
use lang::Definition;
use serde::Deserialize;
use spec::{Address, DigestMap, Lock};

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
    /// An exact release URL identifies a language while drafting an unlocked spec.
    fn language_name(&self, url: &str) -> Option<&str> {
        self.entries.iter().find_map(|entry| match &entry.kind {
            Kind::Language(definition) if entry.url == url => Some(definition.name.as_str()),
            _ => None,
        })
    }

    /// A previous pin wins even when an edit removes and reintroduces its URL.
    pub(crate) fn validate_languages(
        &self,
        languages: &[Address],
        lock: Option<&Lock>,
        load: impl Fn(&str) -> Result<Definition>,
    ) -> Result<()> {
        let mut names = BTreeSet::new();
        for url in languages.iter().map(Address::as_str) {
            let pin = lock.and_then(|lock| lock.digests().get(url));
            let name = match (pin, self.language_name(url)) {
                (None, Some(name)) => name.to_owned(),
                _ => load(url)?.name,
            };
            ensure!(
                names.insert(name.clone()),
                error::Kind::AlreadyExists.message(format!("stopslop.spec has `{name}` already"))
            );
        }
        Ok(())
    }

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
