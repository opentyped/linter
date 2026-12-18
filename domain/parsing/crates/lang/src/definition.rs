//! What a file in `languages/` says.

use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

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
    pub family: Option<String>,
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
    pub imports: Imports,
    /// Its packages, when it has any that say so.
    pub package: Option<Packaging>,
    /// What its syntax means.
    pub(crate) query: Query,
}

/// What some files are read with.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grammar {
    /// The URL of its WASM module, or its path from the language's file.
    pub module: String,
    /// What that is, in hex: who takes the language takes the grammar it was written for.
    pub sha256: String,
    /// What the files end in, without the dot; nothing when they are known by name.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// What its syntax means, beside what the language's query says.
    #[serde(default)]
    pub query: String,
}

/// How an import becomes a file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Imports {
    /// What joins the parts of a path.
    pub separator: String,
    /// What a path may start with, and where that is.
    #[serde(default)]
    pub roots: HashMap<String, Root>,
    /// What [`Root::Here`] is.
    pub here: Here,
    /// File names that stand for their directory; `*` is every one.
    #[serde(default)]
    pub index: Vec<String>,
    /// Whether what is named in a module may be a module itself: `from . import models`.
    #[serde(default)]
    pub submodules: bool,
    /// Whether what a file imports can be imported from it.
    #[serde(default)]
    pub passes_on: bool,
    /// What a path may end in and still be the module without it: `./wallet.js`.
    #[serde(default)]
    pub endings: Vec<String>,
    /// What a name may be besides what is imported by it.
    #[serde(default)]
    pub scope: Scope,
    /// How an import gives names.
    #[serde(default)]
    pub names: Naming,
}

/// What a name in code may be besides what is imported by it.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// From which of those it extends a type has what comes before what is outside it.
    #[serde(default)]
    pub inherited: Inherited,
    /// What a module called `a.b` has of `a`.
    #[serde(default)]
    pub around: Around,
    /// Whether what is imported with everything of something hides what is beside the file.
    #[serde(default)]
    pub hides: bool,
    /// Whether one type may be written in parts, in several files.
    #[serde(default)]
    pub parts: bool,
    /// What types are called.
    #[serde(default)]
    pub types: Typing,
}

/// From which of those it extends a type has names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Inherited {
    /// None.
    #[default]
    Nothing,
    /// Each.
    All,
    /// A class the first, and a struct none: the others are interfaces. An interface each.
    First,
}

/// What a module called `a.b` has of `a`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Around {
    /// What it says: only what is in a module it is written in.
    #[default]
    Said,
    /// Nothing: it is another, and not in that.
    Nothing,
    /// All of it, before what is imported.
    All,
}

/// How an import gives names.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Naming {
    /// What comes between an imported name and what is inside it; the separator if not said.
    member: Option<String>,
    /// What an import's own text starts with, when that has no syntax of its own: `import `.
    pub keyword: Option<String>,
    /// What comes between a path and its alias inside an import's own text.
    #[serde(default)]
    pub alias: Vec<String>,
    /// What opens, parts and closes several in one import: `a::{b, c}`.
    pub groups: Option<[char; 3]>,
    /// The last part of a path that stands for everything in what is before it, and, as an alias,
    /// for nothing.
    #[serde(default)]
    pub all: Vec<String>,
    /// What starts the arguments of a generic name: `Wallet<T>` is `Wallet`.
    pub generics: Option<String>,
    /// The last part of a path that stands for what is before it.
    pub itself: Option<String>,
    /// What an import without an alias is called.
    #[serde(default)]
    pub default: Called,
    /// What the one thing a file may export without a name is known as.
    pub nameless: Option<String>,
}

/// What types are called.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Typing {
    /// Whether `Wallet<T>` is another thing than `Wallet`.
    #[serde(default)]
    pub arity: bool,
    /// Whether a method called as its type is what makes it, and nothing that is named.
    #[serde(default)]
    pub makes: bool,
    /// Whether a name may mean the type of what is called so, too.
    #[serde(default)]
    pub either: bool,
}

/// What an import without an alias is called.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Called {
    /// The last part of its path.
    #[default]
    Last,
    /// The first: `import a.b` is used as `a.b`.
    First,
    /// What the imported file's `@namespace` says.
    Inside,
}

impl Inherited {
    /// Those of `all`, what something of `kind` extends, that it has names from.
    #[must_use]
    pub fn of<T>(self, kind: Kind, all: &[T]) -> &[T] {
        match (self, kind) {
            (Self::Nothing, _) | (Self::First, Kind::Struct | Kind::Enum) => &[],
            (Self::First, Kind::Class) => &all[..all.len().min(1)],
            _ => all,
        }
    }
}

impl Imports {
    /// What comes between an imported name and what is inside it.
    #[must_use]
    pub fn member(&self) -> &str {
        self.names.member.as_deref().unwrap_or(&self.separator)
    }

    /// `name` without its generic arguments.
    #[must_use]
    pub fn plain<'a>(&self, name: &'a str) -> &'a str {
        let start = self.names.generics.as_ref();
        start.and_then(|start| name.split_once(start.as_str())).map_or(name, |(name, _)| name)
    }

    /// Of how many others the generic `name` is as written, where that tells it from others.
    #[must_use]
    pub fn arity(&self, name: &str) -> Option<usize> {
        let start = self.names.generics.as_ref().filter(|_| self.scope.types.arity)?;
        let Some((_, rest)) = name.split_once(start.as_str()) else { return Some(0) };
        let mut depth = 0;
        let parts = rest.chars().filter(|letter| {
            match letter {
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth -= 1,
                _ => {}
            }
            *letter == ',' && depth == 0
        });
        Some(parts.count() + 1)
    }

    /// The parts of `path`, which `joint` joins. Where that is a root too, each one `path`
    /// starts with is: the first is here, every other one further up.
    #[must_use]
    pub fn split(&self, path: &str, joint: &str) -> Vec<String> {
        let rest = path.trim_start_matches(joint);
        let count = if self.roots.contains_key(joint) { path.len() - rest.len() } else { 0 };
        let up = self.roots.iter().find(|(_, root)| matches!(root, Root::Parent));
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
        let rest = rest.filter(|_| self.here != Here::Directory);
        rest.map_or((path, false), |rest| (rest, true))
    }
}

/// Where the first part of a path points.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Root {
    /// The package's source directory; where no file is a module, what is in nothing.
    Package,
    /// The module or directory the file is.
    Here,
    /// The one above [`Self::Here`].
    Parent,
}

/// What an import's path starts from, when it starts with no root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Here {
    /// The namespace it declares, `@namespace`, wherever it is.
    Namespace,
    /// The file's own module, which has what is in the directory of its name.
    Module,
    /// The directory it is in.
    Directory,
    /// Nothing: no file is a module. What is declared has one name in all of them, with those of
    /// what is around it and of the `@namespace`s it is in.
    Anywhere,
}

/// How its packages are known.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packaging {
    /// What the file is called that makes a directory a package, when there is one; `*` is any text.
    pub manifest: Option<String>,
    /// What the file is called that says which packages are worked on together, when that is not
    /// in a manifest.
    pub workspace: Option<String>,
    /// What the files are called that have names for files of the project, for what is below each:
    /// in a list, one stands for another; what one list has comes before the next.
    #[serde(default)]
    pub aliases: Vec<Vec<String>>,
    /// What reads them: the URL of a WASM module, or its path from the language's file.
    pub module: String,
    /// What that is, in hex: needed when it is not here.
    pub sha256: Option<String>,
    /// The packages that come with the language, which no manifest names and no code but their own may be:
    /// what a path starting with one is of. `std`.
    #[serde(default)]
    pub library: Vec<String>,
}

/// What its syntax means.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    pub text: String,
    /// The kinds and shapes it has no syntax for. Every other has to be in the query.
    #[serde(default)]
    pub without: Vec<String>,
    /// The kinds it has, but not each of by syntax alone: a field may be whatever some
    /// method gives the object. What counts them, or asks for none, has no answer.
    #[serde(default)]
    pub partial: Vec<Kind>,
    /// Whether a function may be written in parts, one right after another: those of one name that
    /// take as many parameters are one.
    #[serde(default)]
    pub clauses: bool,
    /// What a name or an import may be written between that is no part of it: `:` of `total: 0`.
    #[serde(default)]
    pub marks: String,
    /// What ends a comment that has an end of its own.
    pub closing: Option<String>,
}

impl Definition {
    /// Whether it is the language of the file at `path`, by what that ends in.
    #[must_use]
    pub fn reads(&self, path: &str) -> bool {
        let end = path.rsplit_once('.').map(|(_, end)| end);
        let known = self.grammars.iter().flat_map(|grammar| &grammar.extensions);
        end.is_some_and(|end| known.into_iter().any(|known| known == end))
    }

    /// The kinds and shapes it has not: a rule that asks for one of them is refused.
    #[must_use]
    pub fn lacks(&self) -> &[String] {
        &self.query.without
    }

    /// What it is for who writes a spec, in Markdown.
    #[must_use]
    pub fn about(&self) -> String {
        let ends = self.grammars.iter().flat_map(|grammar| &grammar.extensions);
        let ends: Vec<String> = ends.map(|end| format!("`.{end}`")).collect();
        let mut lines = vec![format!("`{}`: files that end in {}.", self.name, ends.join(", "))];
        lines.push(match &self.package {
            Some(Packaging { manifest: Some(manifest), workspace: Some(workspace), .. }) => {
                format!("Its packages are read from `{manifest}` and `{workspace}`.")
            }
            Some(Packaging { manifest: Some(manifest), .. }) => {
                format!("Its packages are read from `{manifest}`.")
            }
            _ => "Nothing says what its packages are: what is from outside is unknown.".to_owned(),
        });
        let library = self.package.iter().flat_map(|package| &package.library);
        let library: Vec<String> = library.map(|name| format!("`{name}`")).collect();
        if !library.is_empty() {
            lines.push(format!(
                "It has {} itself: what is of it is no project's.",
                library.join(", ")
            ));
        }
        if !self.query.without.is_empty() {
            let without = self.query.without.join(", ");
            lines.push(format!("It has no {without}: a rule that asks for one is refused."));
        }
        if !self.query.partial.is_empty() {
            let partial: Vec<&str> = self.query.partial.iter().map(|kind| kind.as_str()).collect();
            let partial = partial.join(", ");
            lines.push(format!(
                "Not every {partial} can be seen: a rule that counts them is refused."
            ));
        }
        lines.join("\n")
    }

    /// Whether a file is one with the directory of its name.
    #[must_use]
    pub fn joins(&self) -> bool {
        self.imports.here == Here::Module
    }

    /// Whether all files of a directory are one module.
    #[must_use]
    pub fn shares(&self) -> bool {
        self.imports.index.iter().any(|index| index == "*")
    }

    /// Reads a language's file.
    ///
    /// # Errors
    ///
    /// When it is not one.
    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }
}
