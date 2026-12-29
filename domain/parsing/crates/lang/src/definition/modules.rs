//! How a language's imports become files, and how it writes paths and imports.

use std::collections::HashMap;

use serde::{Deserialize, Deserializer, de};

use super::Scope;

/// A path separator or an explicit member separator must advance past some text.
fn joint<'de, D: Deserializer<'de>, T: From<String>>(deserializer: D) -> Result<T, D::Error> {
    let joint = String::deserialize(deserializer)?;
    if joint.is_empty() {
        return Err(de::Error::custom(
            "`imports.separator` and `imports.names.member` must not be empty",
        ));
    }
    Ok(T::from(joint))
}

/// How an import becomes a file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleSystem {
    /// What joins the parts of a path.
    #[serde(deserialize_with = "joint")]
    pub separator: String,
    /// What a path may start with, and where that is.
    #[serde(default)]
    pub roots: HashMap<String, Anchor>,
    /// What [`Anchor::Home`] is: where a path with no root starts. The file's word is `here`.
    #[serde(rename = "here")]
    pub home: Home,
    /// File names that stand for their directory; `*` is every one.
    #[serde(default)]
    pub index: Vec<String>,
    /// Whether what is named in a module may be a module itself: `from . import models`.
    #[serde(default)]
    pub submodules: bool,
    /// Whether what a file imports can be imported from it.
    #[serde(default)]
    pub(crate) passes_on: bool,
    /// File extensions and their lookup order.
    #[serde(flatten)]
    pub extensions: Extensions,
    /// What a name may be besides what is imported by it.
    #[serde(default)]
    pub scope: Scope,
    /// How an import's text is spelled. The file's word is `names`.
    #[serde(default, rename = "names")]
    pub spelling: Spelling,
}

/// How import paths map to source file extensions.
#[derive(Debug, Deserialize)]
pub struct Extensions {
    /// What a path may end in and still be the module without it: `./wallet.js`.
    #[serde(default)]
    pub endings: Vec<String>,
    /// Extensions tried when the import omits one. Defaults to all endings.
    pub implicit: Option<Vec<String>>,
    /// Source extensions to try first when an import names a compiled output.
    #[serde(default)]
    pub sources: HashMap<String, Vec<String>>,
}

impl ModuleSystem {
    /// Whether each file is a module of its own, which has what is in the directory of its name:
    /// `models.rs` and `models/`.
    #[must_use]
    pub fn has_file_modules(&self) -> bool {
        self.home == Home::Module
    }

    /// Whether each directory is one module, all its files together.
    #[must_use]
    pub fn has_directory_modules(&self) -> bool {
        self.index.iter().any(|index| index == "*")
    }

    /// What comes between an imported name and what is inside it.
    #[must_use]
    pub fn member(&self) -> &str {
        self.spelling.member.as_deref().unwrap_or(&self.separator)
    }

    /// `name` without its generic arguments.
    #[must_use]
    pub fn plain<'a>(&self, name: &'a str) -> &'a str {
        let start = self.spelling.generics.as_ref();
        start.and_then(|start| name.split_once(start.as_str())).map_or(name, |(name, _)| name)
    }

    /// How many generic arguments `name` is written with, where the language tells `Wallet<T>` from
    /// `Wallet`.
    #[must_use]
    pub fn arity(&self, name: &str) -> Option<usize> {
        let start = self.spelling.generics.as_ref().filter(|_| self.scope.types.arity)?;
        let Some((_, rest)) = name.split_once(start.as_str()) else { return Some(0) };
        // The `>` that closes them is in `rest`, and parts nothing.
        Some(text::parts(rest, ',', &[('<', '>'), ('(', ')'), ('[', ']')]).count())
    }

    /// The parts of `path`, which `joint` joins. Where that is a root too, each one `path`
    /// starts with is: the first is here, every other one further up.
    /// An empty joint leaves a nonempty path whole.
    #[must_use]
    pub fn split(&self, path: &str, joint: &str) -> Vec<String> {
        if joint.is_empty() {
            return if path.is_empty() { Vec::new() } else { vec![path.to_owned()] };
        }
        let rest = path.trim_start_matches(joint);
        let count = if self.roots.contains_key(joint) { path.len() - rest.len() } else { 0 };
        let up = self.roots.iter().find(|(_, root)| matches!(root, Anchor::Parent));
        let up = up.map_or(joint, |(up, _)| up.as_str());
        let roots = (0..count / joint.len()).map(|at| if at == 0 { joint } else { up });
        let parts = rest.split(joint).filter(|part| !part.is_empty());
        roots.chain(parts).map(str::to_owned).collect()
    }

    /// `path` without the separator it starts with, and whether it had one: `::std::fs` and
    /// `\\exec` are from the root, whatever is called so nearer by.
    #[must_use]
    pub fn unrooted<'a>(&self, path: &'a str) -> (&'a str, bool) {
        let rest = path.strip_prefix(self.separator.as_str());
        let rest = rest.filter(|_| self.home != Home::Directory);
        rest.map_or((path, false), |rest| (rest, true))
    }
}

/// Where a path that starts with a word of its own points: `crate`, `self`, `super`.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anchor {
    /// The package's source directory; where no file is a module, what is in nothing.
    Package,
    /// The file's [`Home`]: the module or directory it is. The file's word is `here`.
    #[serde(rename = "here")]
    Home,
    /// The one above [`Self::Home`].
    Parent,
}

/// The module a file's code is in: where a path that starts with no root and no
/// [`Anchor`] starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Home {
    /// The namespace it declares, `@namespace`, wherever it is.
    Namespace,
    /// The file's own module, which has what is in the directory of its name.
    Module,
    /// The directory it is in.
    Directory,
    /// Nothing: no file is a module. What is declared has one name in all of them, with those of
    /// what is around it and of the `@namespace`s it is in: it is known anywhere by it, as its
    /// word says.
    #[serde(rename = "anywhere")]
    Nothing,
}

/// How an import's text is spelled, and what it is called by where it says nothing.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spelling {
    /// What comes between an imported name and what is inside it; the separator if not said.
    #[serde(default, deserialize_with = "joint")]
    pub(crate) member: Option<String>,
    /// What an import's own text starts with, when that has no syntax of its own: `import `.
    pub(crate) keyword: Option<String>,
    /// What comes between a path and its alias inside an import's own text.
    #[serde(default)]
    pub(crate) alias: Vec<String>,
    /// What opens, parts and closes several in one import: `a::{b, c}`.
    pub(crate) groups: Option<[char; 3]>,
    /// The last part of a path that stands for everything in what is before it, and, as an alias,
    /// for nothing.
    #[serde(default)]
    pub(crate) all: Vec<String>,
    /// What starts the arguments of a generic name: `Wallet<T>` is `Wallet`.
    pub(crate) generics: Option<String>,
    /// The last part of a path that stands for what is before it.
    pub(crate) itself: Option<String>,
    /// What an import without an alias is called.
    #[serde(default)]
    pub(crate) default: Naming,
    /// What the one thing a file may export without a name is known as.
    pub nameless: Option<String>,
}

/// The name an import is known by where its text gives none: no alias, no group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Naming {
    /// The last part of its path.
    #[default]
    Last,
    /// The first: `import a.b` is used as `a.b`.
    First,
    /// What the imported file's `@namespace` says. The file's word is `inside`.
    #[serde(rename = "inside")]
    Declared,
}

#[cfg(test)]
mod tests {
    use super::ModuleSystem;

    #[test]
    fn arity_counts_the_arguments_outside_their_brackets() {
        let toml = "separator = \".\"\nhere = \"anywhere\"\nscope.types.arity = true\nnames.generics = \"<\"";
        let system: ModuleSystem = toml::from_str(toml).unwrap();
        assert_eq!(system.arity("Wallet"), Some(0));
        assert_eq!(system.arity("Wallet<T>"), Some(1));
        assert_eq!(system.arity("Map<K, Func<(A, B), C[]>, V>"), Some(3));
        assert_eq!(system.arity("Map<K, Tuple<A, B[2, 3]>>"), Some(2));
    }
}
