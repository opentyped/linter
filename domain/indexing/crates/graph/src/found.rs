//! The answer: what a name is.

use lang::{Imports, Path};

use crate::{Origin, Spelled, Target};

/// What looking a name up came to.
#[derive(Clone)]
pub(crate) struct Found {
    /// What it is called in full, in its parts, where every name is known by that.
    pub(crate) name: Vec<String>,
    pub(crate) target: Target,
    /// The node, when it is known.
    pub(crate) to: Option<u32>,
    /// What it is outside, when the project only passes it on.
    pub(crate) origins: Vec<Origin>,
}

impl Found {
    pub(crate) const fn at(target: Target, to: Option<u32>) -> Self {
        Self { name: Vec::new(), target, to, origins: Vec::new() }
    }

    /// What is called `name`, and nothing else is known of.
    pub(crate) fn named(name: Vec<String>) -> Self {
        Self { name, ..Self::at(Target::Unknown, None) }
    }

    /// Something inside it, by the parts `rest`.
    pub(crate) fn inside(mut self, rest: &[String]) -> Self {
        self.name.extend_from_slice(rest);
        self
    }
}

impl Spelled {
    /// What is called `text`, as it is.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned(), path: 0 }
    }

    /// What an import is of, without what it takes from there.
    #[must_use]
    pub fn whole(&self) -> &str {
        &self.text[..self.path]
    }

    /// `path`, as an import has it, and `more` inside it.
    pub(crate) fn of(imports: &Imports, path: &Path, more: &[String]) -> Self {
        let names = path.member.iter().chain(more);
        let text = names.fold(path.text.clone(), |text, name| text + imports.member() + name);
        Self { text, path: path.text.len() }
    }
}
