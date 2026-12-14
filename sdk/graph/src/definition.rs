//! What a file in `languages/` says.

use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

/// A language's file, as written in `languages/`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// What it is called.
    pub name: String,
    /// Languages of one family import each other's files; its own name if not said.
    pub(crate) family: Option<String>,
    /// Its grammars: more than one when some files are written in a dialect.
    pub grammars: Vec<Grammar>,
    /// How names are public, when it is not by syntax.
    pub(crate) public: Option<Public>,
    /// The kinds and shapes it has no syntax for. Every other has to be in the query.
    #[serde(default)]
    pub(crate) without: Vec<String>,
    pub(crate) imports: Imports,
    pub(crate) package: Option<Package>,
    pub(crate) query: Text,
}

/// What some of a language's files are read with.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grammar {
    /// The URL or path of its WASM module.
    pub module: String,
    /// What the files end in, without the dot.
    pub(crate) extensions: Vec<String>,
    /// What the query has beside the language's, for syntax only this dialect has.
    #[serde(default)]
    pub(crate) query: String,
}

/// How an import becomes a file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Imports {
    /// What joins the parts of a path.
    pub(crate) separator: String,
    /// What a path may start with, and where that is.
    #[serde(default)]
    pub(crate) roots: HashMap<String, Root>,
    /// What [`Root::Here`] is.
    pub(crate) here: Here,
    /// File names that stand for their directory; `*` is every one.
    #[serde(default)]
    pub(crate) index: Vec<String>,
    /// Whether what is named in a module may be a module itself: `from . import models`.
    #[serde(default)]
    pub(crate) submodules: bool,
    /// Whether what a file imports can be imported from it.
    #[serde(default)]
    pub(crate) passes_on: bool,
    /// What a path may end in and still be the module without it: `./wallet.js`.
    #[serde(default)]
    pub(crate) endings: Vec<String>,
    #[serde(default)]
    pub(crate) names: Naming,
}

/// How an import gives names.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Naming {
    /// What comes between an imported name and what is inside it; the separator if not said.
    member: Option<String>,
    /// What comes between a path and its alias inside an import's own text.
    pub(crate) alias: Option<String>,
    /// Whether one import may name several: `a::{b, c}`.
    #[serde(default)]
    pub(crate) groups: bool,
    /// The last part of a path that stands for what is before it.
    pub(crate) itself: Option<String>,
    /// What an import without an alias is called.
    #[serde(default)]
    pub(crate) default: Called,
}

/// What an import without an alias is called.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Called {
    /// The last part of its path.
    #[default]
    Last,
    /// The first: `import a.b` is used as `a.b`.
    First,
    /// What the imported file's `@namespace` says.
    Inside,
}

impl Imports {
    /// What comes between an imported name and what is inside it.
    pub(crate) fn member(&self) -> &str {
        self.names.member.as_deref().unwrap_or(&self.separator)
    }
}

/// A language where the name itself says it is public.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Public {
    /// Every name is.
    Always,
    /// Those that start with a capital: Go.
    Capital,
    /// Those that do not start with `_`: Python.
    Plain,
}

impl Public {
    pub(crate) fn is(self, name: &str) -> bool {
        match self {
            Self::Always => true,
            Self::Capital => name.starts_with(char::is_uppercase),
            Self::Plain => !name.starts_with('_'),
        }
    }
}

/// Where the first part of a path points.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Root {
    /// The package's source directory.
    Package,
    /// The module or directory the file is.
    Here,
    /// The one above [`Self::Here`].
    Parent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Here {
    /// The namespace it declares, `@namespace`, wherever it is.
    Namespace,
    /// The file's own module.
    Module,
    /// The directory it is in.
    Directory,
}

/// How a package says its name and dependencies.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Package {
    /// The file's name.
    pub(crate) manifest: String,
    pub(crate) format: Format,
    /// Where its name is: keys joined by `.`, or before it on a line.
    pub(crate) name: String,
    /// What is replaced in a name to write it in code.
    pub(crate) rename: Option<[String; 2]>,
    /// Where it lists what it depends on.
    #[serde(default)]
    pub(crate) tables: Tables,
    /// Whether code calls a package what its manifest does: `requests`, but `PyYAML` is `yaml`.
    #[serde(default)]
    pub(crate) called_so: bool,
    /// The directories its code may be in.
    pub(crate) sources: Vec<String>,
}

/// The tables of a manifest that list dependencies, their keys joined by `.`; `*` is every key.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tables {
    /// Of what the package is made of.
    pub(crate) used: Vec<String>,
    /// Of what only its tests and tools use.
    #[serde(default)]
    pub(crate) development: Vec<String>,
    /// The one packages below it refer to by name.
    pub(crate) shared: Option<String>,
    /// The key of a dependency's own name, when it is listed by another.
    pub(crate) renamed: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Format {
    Toml,
    Json,
    /// `go.mod`.
    Go,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Text {
    pub(crate) text: String,
}

impl Definition {
    /// Reads a language's file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }
}
