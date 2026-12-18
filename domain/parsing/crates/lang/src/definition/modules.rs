//! How a language's imports become files, and how it writes paths.

use std::collections::HashMap;

use serde::Deserialize;

use super::{Anchor, Home, Scope, Spelling};

/// How an import becomes a file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleSystem {
    /// What joins the parts of a path.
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
    pub passes_on: bool,
    /// What a path may end in and still be the module without it: `./wallet.js`.
    #[serde(default)]
    pub endings: Vec<String>,
    /// What a name may be besides what is imported by it.
    #[serde(default)]
    pub scope: Scope,
    /// How an import's text is spelled. The file's word is `names`.
    #[serde(default, rename = "names")]
    pub spelling: Spelling,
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

    /// Of how many others the generic `name` is as written, where that tells it from others.
    #[must_use]
    pub fn arity(&self, name: &str) -> Option<usize> {
        let start = self.spelling.generics.as_ref().filter(|_| self.scope.types.arity)?;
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
