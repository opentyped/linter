//! A language's definition: what a file of `languages/` says, read whole and checked, with no
//! grammar loaded.

mod anchor;
mod grammar;
mod home;
mod inheritance;
mod modules;
mod naming;
mod nesting;
mod packaging;
mod scope;
mod spelling;
mod syntax;
mod typing;

use std::{fmt, str::FromStr};

use serde::Deserialize;

pub(crate) use self::syntax::Syntax;
pub use self::{
    anchor::Anchor, grammar::Grammar, home::Home, inheritance::Inheritance, modules::ModuleSystem,
    naming::Naming, nesting::Nesting, packaging::Packaging, scope::Scope, spelling::Spelling,
    typing::Typing,
};
use crate::Kind;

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
    pub grammars: Vec<Grammar>,
    /// What marks a directory of code that was installed or built, as the language or its own
    /// tools define it: a directory's name, or after `/` a file they put in it. A language
    /// where nothing does says so: `[]`.
    pub installed: Vec<String>,
    /// The files that are tests, as globs from the directory of their package: those that what runs
    /// them takes when nobody tells it which. A language whose code says it, or where nothing does, has none.
    #[serde(default)]
    pub tests: Vec<String>,
    /// How its imports become files.
    pub imports: ModuleSystem,
    /// Its packages, when it has any that say so.
    pub package: Option<Packaging>,
    /// Its syntax. The file's word is `query`.
    #[serde(rename = "query")]
    pub(crate) syntax: Syntax,
}

impl Definition {
    /// What it shares files with: its family's name, or its own.
    #[must_use]
    pub fn family(&self) -> &str {
        self.family.as_deref().unwrap_or(&self.name)
    }

    /// Whether it is the language of the file at `path`, by what that ends in.
    #[must_use]
    pub fn reads(&self, path: &str) -> bool {
        let end = path.rsplit_once('.').map(|(_, end)| end);
        let known = self.grammars.iter().flat_map(|grammar| &grammar.extensions);
        end.is_some_and(|end| known.into_iter().any(|known| known == end))
    }

    /// Whether it has no such kind or shape at all, by its word: a rule that asks for one is
    /// refused.
    #[must_use]
    pub fn lacks(&self, word: &str) -> bool {
        self.syntax.without.iter().any(|without| without == word)
    }

    /// Whether its syntax says each `kind` there is.
    #[must_use]
    pub fn tells(&self, kind: Kind) -> bool {
        !self.syntax.partial.contains(&kind)
    }

    /// Whether a file is one with the directory of its name.
    #[must_use]
    pub fn joins(&self) -> bool {
        self.imports.here == Home::Module
    }

    /// Whether all files of a directory are one module.
    #[must_use]
    pub fn shares(&self) -> bool {
        self.imports.index.iter().any(|index| index == "*")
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
        write!(f, "{}", self.syntax)
    }
}
