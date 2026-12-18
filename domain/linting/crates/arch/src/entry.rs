use std::fmt::{self, Display, Formatter};

use lang::Definition;
use serde::{Deserialize, Serialize};
use spec::{Digest, Module};

/// A rule or language of a release.
#[derive(Debug)]
pub struct Entry {
    /// What a spec calls it.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Where its module or file is.
    pub url: String,
    /// What that is; nothing when who built this did not build the release too.
    pub sha256: Option<Digest>,
}

/// What an [`Entry`] is.
#[derive(Debug)]
pub enum Kind {
    /// A rule.
    Rule {
        /// What it is about.
        subject: Subject,
        /// All it says of itself, in Markdown.
        about: String,
        /// What it finds in a small repository.
        example: Example,
    },
    /// A language, as its file defines it.
    Language(Box<Definition>),
}

/// What a rule is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// A spec, and what is found with it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Example {
    /// Its checks, without what names modules.
    pub spec: String,
    /// What is said of the files it is held against.
    pub findings: String,
}

impl Entry {
    /// All of what it says of itself, in Markdown.
    #[must_use]
    pub fn about(&self) -> String {
        match &self.kind {
            Kind::Rule { about, .. } => about.clone(),
            Kind::Language(definition) => definition.to_string(),
        }
    }

    /// What it finds in a small repository, when it is a rule.
    #[must_use]
    pub fn example(&self) -> Option<&Example> {
        match &self.kind {
            Kind::Rule { example, .. } => Some(example),
            Kind::Language(_) => None,
        }
    }

    /// What it is for, on one line: its first sentence, without its name.
    #[must_use]
    pub fn summary(&self) -> String {
        let about = self.about();
        let first = about.split("\n\n").next().unwrap_or_default().replace('\n', " ");
        let said = first.split_once("`: ").map_or(first.as_str(), |(_, said)| said);
        let end = said.find(". ").map_or(said, |at| &said[..at]);
        end.trim_end_matches('.').to_owned()
    }

    /// It as a spec names it.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        match self.kind {
            Kind::Language(_) => Module::Language(&self.url),
            Kind::Rule { .. } => Module::Rule(&self.name, &self.url),
        }
    }
}

/// Its subject, as a catalog writes it.
impl Display for Kind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Rule { subject, .. } => subject.serialize(f),
            Self::Language(_) => f.write_str("language"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Example, Kind, Subject};

    #[test]
    fn says_it_on_one_line() {
        let about =
            "`uses`: the layers this one may\ndepend on. And more.\n\nA paragraph.".to_owned();
        let example = Example { spec: String::new(), findings: String::new() };
        let entry = Entry {
            name: "uses".to_owned(),
            kind: Kind::Rule { subject: Subject::Architecture, about, example },
            url: "https://x.y/uses.wasm".to_owned(),
            sha256: None,
        };
        assert_eq!(entry.summary(), "the layers this one may depend on");
        assert_eq!(entry.module().to_string(), "rule \"uses\" \"https://x.y/uses.wasm\"");
        assert_eq!(entry.kind.to_string(), "architecture");
    }
}
