use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

/// All there is in a release.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Catalog {
    /// The release: `v0.1.0`.
    pub version: String,
    /// By subject, and then by name.
    pub entries: Vec<Entry>,
}

/// One rule or language.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    /// What a spec calls it.
    pub name: String,
    /// What it is.
    pub subject: Subject,
    /// All of what it says of itself, in Markdown.
    pub about: String,
    /// What it finds in a small repository, when it is a rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<Example>,
    /// What the files of a language end in, without the dot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    /// Where its module or file is.
    pub url: String,
    /// What that is, in hex.
    pub sha256: String,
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

/// A spec, and what is found with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Example {
    /// Its checks, without what names modules.
    pub spec: String,
    /// What is said of the files it is held against.
    pub findings: String,
}

impl Catalog {
    /// Its file's name in a release.
    pub const FILE: &str = "catalog.json";

    /// Reads the text of one.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        serde_json::from_str(text).context("is no catalog")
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

    /// What the line of a spec that names it starts with.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self.subject {
            Subject::Language => "language ",
            _ => "rule ",
        }
    }

    /// The line of a spec that names it.
    #[must_use]
    pub fn line(&self) -> String {
        let name = match self.subject {
            Subject::Language => String::new(),
            _ => format!("\"{}\" ", self.name),
        };
        format!("{}{name}\"{}\"", self.word(), self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Subject};

    #[test]
    fn says_it_on_one_line() {
        let about =
            "`uses`: the layers this one may\ndepend on. And more.\n\nA paragraph.".to_owned();
        let (url, sha256) = ("https://x.y/uses.wasm".to_owned(), String::new());
        let name = "uses".to_owned();
        let entry = Entry {
            name,
            subject: Subject::Architecture,
            about,
            example: None,
            extensions: Vec::new(),
            url,
            sha256,
        };
        assert_eq!(entry.summary(), "the layers this one may depend on");
        assert_eq!(entry.line(), "rule \"uses\" \"https://x.y/uses.wasm\"");
    }
}
