//! The catalog of a release: its rules and languages.

mod entry;
mod example;
mod subject;

pub use entry::{Entry, Kind};
pub use example::Example;
pub use subject::Subject;

use std::str::FromStr;

use anyhow::{Context as _, Error, Result, bail};
use lang::Definition;
use serde::{
    Deserialize,
    de::{IntoDeserializer as _, value},
};
use spec::{Digest, DigestMap};

/// What is said of a text that is no catalog.
const REFUSED: &str = "is no catalog";

/// All there is in a release: its rules and languages.
#[derive(Debug)]
pub struct Catalog {
    /// The release: `v0.1.4`.
    pub version: String,
    /// By subject, and then by name.
    pub entries: Vec<Entry>,
}

/// A catalog as a release writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listing {
    version: String,
    entries: Vec<Listed>,
}

/// An entry as a release writes it: a language is of the subject `language`, and has its definition's text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    name: String,
    subject: String,
    #[serde(default)]
    about: String,
    example: Option<Example>,
    definition: Option<String>,
    url: String,
    sha256: Option<Digest>,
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

    /// The one called `name`; none when it has none.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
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

impl Listed {
    /// It, read: a language's definition is named when it does not read.
    fn entry(self) -> Result<Entry> {
        let Self { name, subject, about, example, definition, url, sha256 } = self;
        let kind = match (subject.as_str(), definition, example) {
            ("language", Some(text), None) => {
                Kind::Language(Box::new(text.parse::<Definition>().with_context(|| name.clone())?))
            }
            (_, None, Some(example)) => {
                let subject: Result<Subject, value::Error> =
                    Subject::deserialize(subject.as_str().into_deserializer());
                Kind::Rule { subject: subject.context(REFUSED)?, about, example }
            }
            _ => bail!("{REFUSED}: `{name}` is neither a rule with an example nor a language"),
        };
        Ok(Entry { name, kind, url, sha256 })
    }
}

/// One is read from its JSON; each language's definition is read with it.
impl FromStr for Catalog {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let Listing { version, entries } = serde_json::from_str(text).context(REFUSED)?;
        let entries = entries.into_iter().map(Listed::entry).collect::<Result<_>>()?;
        Ok(Self { version, entries })
    }
}
