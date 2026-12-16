use lang::{Imports, Path};

use crate::{Origin, Spelled, Target};

/// Where a name leads.
#[derive(Clone)]
pub(crate) struct Found {
    pub(crate) target: Target,
    /// The node, when it is known.
    pub(crate) to: Option<u32>,
    /// What it is outside, when the project only passes it on.
    pub(crate) origins: Vec<Origin>,
}

impl Found {
    pub(crate) const fn at(target: Target, to: Option<u32>) -> Self {
        Self { target, to, origins: Vec::new() }
    }
}

impl Spelled {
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
