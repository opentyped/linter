use std::fmt::{self, Display, Formatter};

use anyhow::{Context as _, Result};
use lang::Definition;
use serde::{Deserialize, Serialize};
use spec::Module;

/// All there is in a release.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// The release: `v0.1.0`.
    pub version: String,
    /// By subject, and then by name.
    pub entries: Vec<Entry>,
}

/// One rule or language.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// What a spec calls it.
    pub name: String,
    /// What it is.
    pub subject: Subject,
    /// All of what it says of itself, in Markdown.
    #[serde(default)]
    pub about: String,
    /// What it finds in a small repository, when it is a rule.
    pub example: Option<Example>,
    /// The file of a language.
    pub definition: Option<String>,
    /// What the files of a language end in, without the dot.
    #[serde(skip)]
    pub extensions: Vec<String>,
    /// Where its module or file is.
    pub url: String,
    /// What that is, in hex; nothing when who built this did not build the release too.
    pub sha256: Option<String>,
}

/// What an [`Entry`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    /// What may use what.
    Architecture,
    /// What code is like.
    Code,
    /// Which files there are.
    Files,
    /// What another tool says.
    Tool,
    /// A language files are read in.
    Language,
}

impl Display for Subject {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        // As it is written in a catalog.
        self.serialize(f)
    }
}

/// A spec, and what is found with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Example {
    /// Its checks, without what names modules.
    pub spec: String,
    /// What is said of the files it is held against.
    pub findings: String,
}

impl Catalog {
    /// That of the release this program is of; one that was built by hand is of none.
    ///
    /// # Errors
    ///
    /// Never, when the release was made as it is tested.
    pub fn own() -> Result<Option<Self>> {
        let text = include_str!(concat!(env!("OUT_DIR"), "/offered.json"));
        if text.is_empty() { Ok(None) } else { Self::parse(text).map(Some) }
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

    /// Reads the text of one.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        let mut all: Self = serde_json::from_str(text).context("is no catalog")?;
        for entry in &mut all.entries {
            let Some(definition) = &entry.definition else { continue };
            let language = Definition::parse(definition).with_context(|| entry.name.clone())?;
            entry.about = language.about();
            entry.extensions = language.grammars.into_iter().flat_map(|it| it.extensions).collect();
        }
        Ok(all)
    }

    /// The one called `name`.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }
}

impl Entry {
    /// What it is for, on one line: its first sentence, without its name.
    #[must_use]
    pub fn summary(&self) -> String {
        let first = self.about.split("\n\n").next().unwrap_or_default().replace('\n', " ");
        let said = first.split_once("`: ").map_or(first.as_str(), |(_, said)| said);
        let end = said.find(". ").map_or(said, |at| &said[..at]);
        end.trim_end_matches('.').to_owned()
    }

    /// It as a spec names it.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        match self.subject {
            Subject::Language => Module::Language(&self.url),
            _ => Module::Rule(&self.name, &self.url),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Subject};

    #[test]
    fn says_it_on_one_line() {
        let about =
            "`uses`: the layers this one may\ndepend on. And more.\n\nA paragraph.".to_owned();
        let (url, sha256) = ("https://x.y/uses.wasm".to_owned(), None);
        let name = "uses".to_owned();
        let entry = Entry {
            name,
            subject: Subject::Architecture,
            about,
            example: None,
            definition: None,
            extensions: Vec::new(),
            url,
            sha256,
        };
        assert_eq!(entry.summary(), "the layers this one may depend on");
        assert_eq!(entry.module().to_string(), "rule \"uses\" \"https://x.y/uses.wasm\"");
    }
}
