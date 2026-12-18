//! What a written name means.

use super::{Origin, Target, Whole};
use crate::source::Files;

/// Where what a name names is declared, and what it is outside when the project only passes it on.
#[derive(Clone)]
pub(crate) struct Meaning {
    pub(crate) target: Target,
    /// The node, when it is known.
    pub(crate) to: Option<u32>,
    /// What it is outside, when the project only passes it on.
    pub(crate) origins: Vec<Origin>,
}

impl Meaning {
    pub(crate) const fn at(target: Target, to: Option<u32>) -> Self {
        Self { target, to, origins: Vec::new() }
    }

    /// The declaration `node` of `graph`.
    pub(crate) fn node(files: Files, node: u32) -> Self {
        Self::at(Target::File(files.nodes[node as usize].file), Some(node))
    }
}

impl From<Whole> for Meaning {
    fn from(Whole { target, to, .. }: Whole) -> Self {
        Self::at(target, to)
    }
}
