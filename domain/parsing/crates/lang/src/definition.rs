//! A language's definition: what a file of `languages/` says, read whole and checked, with no
//! grammar loaded.

mod capture;
mod digest;
mod grammar;
pub mod modules;
mod packaging;
mod query;
pub mod scope;

use std::{fmt, str::FromStr};

use serde::Deserialize;

pub(crate) use self::query::Query;
pub(crate) use self::{capture::Capture, grammar::Grammar};
pub use self::{modules::ModuleSystem, packaging::Packaging, scope::Scope};
use crate::unit::declaration::Kind;

/// A language's file, as written in `languages/`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// What it is called.
    pub name: String,
    /// What the name of a file ends in, before its extension, that only says what is in another:
    /// `wallet.d.ts`. It is the module `wallet` where nothing else is.
    #[serde(default)]
    pub aside: Vec<String>,
    /// Languages of one family import each other's files; its own name if not said.
    family: Option<String>,
    /// Its grammars: more than one when some files are written in a dialect.
    pub(crate) grammars: Vec<Grammar>,
    /// What a directory of code that was installed or built is known by, as the language or its
    /// own tools define it: a directory's name, or after `/` a file they put in it. A language
    /// where nothing tells one says so: `[]`.
    pub installed: Vec<String>,
    /// The files that are tests, as globs from the directory of their package: those that what runs
    /// them takes when nobody tells it which. A language whose code says it, or where nothing does, has none.
    #[serde(default)]
    pub tests: Vec<String>,
    /// How its imports become files. The file's word is `imports`.
    #[serde(rename = "imports")]
    pub modules: ModuleSystem,
    /// Its packages, when it has any that say so.
    pub package: Option<Packaging>,
    /// Its query, and what is said beside it.
    pub(crate) query: Query,
}

impl Definition {
    /// What it shares files with: its family's name, or its own.
    #[must_use]
    pub fn family(&self) -> &str {
        self.family.as_deref().unwrap_or(&self.name)
    }

    /// Grammar and package reader locations relative to this definition.
    pub fn readers(&self) -> impl Iterator<Item = &str> {
        let grammars = self.grammars.iter().map(|grammar| grammar.module.as_str());
        grammars.chain(self.package.iter().map(|pack| pack.module.as_str()))
    }

    /// Whether it is the language of the file at `path`, by what that ends in.
    #[must_use]
    pub fn reads(&self, path: &str) -> bool {
        let end = path.rsplit_once('.').map(|(_, end)| end);
        end.is_some_and(|end| self.grammars.iter().any(|grammar| grammar.reads(end)))
    }

    /// Whether it has no such kind or shape at all, by its word: a rule that asks for one is
    /// refused.
    #[must_use]
    pub fn lacks(&self, word: &str) -> bool {
        self.query.without.iter().any(|without| without == word)
    }

    /// Whether its syntax says each `kind` there is.
    #[must_use]
    pub fn tells(&self, kind: Kind) -> bool {
        !self.query.partial.contains(&kind)
    }
}

impl FromStr for Definition {
    type Err = anyhow::Error;

    /// Reads a language's file.
    fn from_str(text: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(text)?)
    }
}

impl fmt::Display for Definition {
    /// What it is for who writes a spec, in Markdown.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ends = self.grammars.iter().flat_map(|grammar| &grammar.extensions);
        let ends: Vec<String> = ends.map(|end| format!("`.{end}`")).collect();
        writeln!(f, "`{}`: files that end in {}.", self.name, ends.join(", "))?;
        match &self.package {
            Some(package) => write!(f, "{package}")?,
            None => f.write_str(Packaging::UNKNOWN)?,
        }
        write!(f, "{}", self.query)
    }
}

#[cfg(test)]
mod tests {
    use super::Definition;

    /// A digest misspelt is refused when the definition is read, not when its module loads: a grammar's, and that of
    /// what reads its packages.
    #[test]
    fn refuses_a_misspelt_digest() {
        let rust = include_str!("../../../languages/rust.toml");
        let refused =
            |text: &str| text.parse::<Definition>().err().map(|error| format!("{error:#}"));
        assert_eq!(refused(rust), None);
        let grammar = rust.replacen("sha256 = \"", "sha256 = \"g", 1);
        assert!(refused(&grammar).is_some_and(|told| told.contains("is no SHA-256")));
        let package = rust.replacen("[package]\n", "[package]\nsha256 = \"24c89bd\"\n", 1);
        assert!(refused(&package).is_some_and(|told| told.contains("`24c89bd` is no SHA-256")));
    }

    /// A digest a person writes is read in either case, and is the same digest: a grammar's, and that of what reads
    /// its packages.
    #[test]
    fn reads_a_digest_in_either_case() -> anyhow::Result<()> {
        let rust = include_str!("../../../languages/rust.toml");
        let grammar =
            |definition: &Definition| definition.grammars.first().map(|grammar| grammar.sha256);
        let lower = rust.parse::<Definition>()?;
        let digest = grammar(&lower).map(|digest| digest.to_string()).unwrap_or_default();
        let upper = rust.replacen(&digest, &digest.to_uppercase(), 1).parse::<Definition>()?;
        assert!(digest.bytes().any(|digit| digit.is_ascii_lowercase()));
        assert_eq!(grammar(&upper), grammar(&lower));
        let package = format!("[package]\nsha256 = \"{}\"\n", digest.to_uppercase());
        let package = rust.replacen("[package]\n", &package, 1).parse::<Definition>()?;
        assert_eq!(package.package.and_then(|package| package.sha256), grammar(&lower));
        Ok(())
    }
}
