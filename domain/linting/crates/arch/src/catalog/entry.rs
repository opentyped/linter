use std::fmt::{self, Display, Formatter};

use anyhow::{Error, Result, anyhow, bail};
use hash::Sha256;
use lang::Definition;
use serde::{
    Deserialize, Serialize as _,
    de::{IntoDeserializer as _, value},
};
use spec::Module;

use super::{example::Example, subject::Subject};

/// A rule or language of a release.
#[derive(Debug, Deserialize)]
#[serde(try_from = "Record")]
pub struct Entry {
    /// What a spec calls it.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Where its module or file is.
    pub url: String,
    /// What that is; nothing when who built this did not build the release too.
    pub sha256: Option<Sha256>,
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
        let first =
            about.split_once("\n\n").map_or(about.as_str(), |(first, _)| first).replace('\n', " ");
        let named = format!("`{}`: ", self.name);
        let said = first.strip_prefix(&named).unwrap_or(&first);
        let end = said.find(". ").map_or(said, |at| &said[..at]);
        end.trim_end_matches('.').to_owned()
    }

    /// It as a spec names it.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        match self.kind {
            Kind::Language(_) => Module::Language(&self.url),
            Kind::Rule { .. } => Module::Rule { name: &self.name, address: &self.url },
        }
    }
}

/// A rule or language, as the catalog of a release writes it: a language is of the subject `language`, and has its
/// definition's text. Nothing but [`Entry`] is read from it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    /// What a spec calls it.
    name: String,
    /// What it is about, or `language`.
    subject: String,
    /// What a rule says of itself.
    #[serde(default)]
    about: String,
    /// What a rule finds in a small repository.
    example: Option<Example>,
    /// A language's definition, as its file has it.
    definition: Option<String>,
    /// Where its module or file is.
    url: String,
    /// What that is, when the release was built with it.
    sha256: Option<Sha256>,
}

/// One is read from its form in a release: a language's definition is named when it does not read.
impl TryFrom<Record> for Entry {
    type Error = Error;

    fn try_from(record: Record) -> Result<Self> {
        let Record { name, subject, about, example, definition, url, sha256 } = record;
        let kind = match (subject.as_str(), definition, example) {
            ("language", Some(text), None) => {
                // What reads the catalog keeps only the message of an error: its reason is said in it.
                let definition = text.parse::<Definition>();
                Kind::Language(Box::new(definition.map_err(|error| anyhow!("{name}: {error:#}"))?))
            }
            (_, None, Some(example)) => {
                let subject: Result<Subject, value::Error> =
                    Subject::deserialize(subject.as_str().into_deserializer());
                Kind::Rule { subject: subject?, about, example }
            }
            _ => bail!("`{name}` is neither a rule with an example nor a language"),
        };
        Ok(Self { name, kind, url, sha256 })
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
    use super::{Entry, Kind};
    use crate::catalog::{example::Example, subject::Subject};

    /// The rule `uses`, that says `about` of itself.
    fn uses(about: &str) -> Entry {
        let example = Example { spec: String::new(), findings: String::new() };
        Entry {
            name: "uses".to_owned(),
            kind: Kind::Rule { subject: Subject::Architecture, about: about.to_owned(), example },
            url: "https://x.y/uses.wasm".to_owned(),
            sha256: None,
        }
    }

    #[test]
    fn says_it_on_one_line() {
        let entry = uses("`uses`: the layers this one may\ndepend on. And more.\n\nA paragraph.");
        assert_eq!(entry.summary(), "the layers this one may depend on");
        assert_eq!(entry.module().to_string(), "rule \"uses\" \"https://x.y/uses.wasm\"");
        assert_eq!(entry.kind.to_string(), "architecture");
    }

    #[test]
    fn its_name_is_cut_and_nothing_else() {
        let entry = uses("What `uses`: and `may` say. And more.");
        assert_eq!(entry.summary(), "What `uses`: and `may` say");
    }
}
