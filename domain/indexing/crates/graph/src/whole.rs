//! What a name is where every name is known by the whole of it.

use crate::Target;

/// A whole name, and where what it names is, when that is known.
#[derive(Clone)]
pub(crate) struct Whole {
    /// What it is called in full, in its parts.
    pub(crate) name: Vec<String>,
    pub(crate) target: Target,
    /// The node, when it is known.
    pub(crate) to: Option<u32>,
}

impl Whole {
    /// What is at `target`, by no name yet.
    pub(crate) const fn at(target: Target, to: Option<u32>) -> Self {
        Self { name: Vec::new(), target, to }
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
