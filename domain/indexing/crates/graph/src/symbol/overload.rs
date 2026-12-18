//! Functions that have another of their name beside them.

use std::collections::{HashMap, HashSet};

use lang::Kind;

use super::Id;
use crate::file::Files;

/// The functions that have another of their name beside them: which is called, the types of what is passed say.
pub(crate) struct Overloads(HashSet<Id>);

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(files: Files) -> Self {
        let mut by_name: HashMap<(u32, Option<u32>, &str), Vec<Id>> = HashMap::new();
        let called = files
            .nodes
            .iter()
            .filter(|it| matches!(it.declaration.kind, Kind::Function | Kind::Method));
        for node in called {
            let at = (node.file, node.declaration.parent, node.declaration.name.as_str());
            by_name.entry(at).or_default().push(Id::of(node));
        }
        Self(by_name.into_values().filter(|all| all.len() > 1).flatten().collect())
    }

    /// Whether `node` is one of them.
    pub(crate) fn contains(&self, node: Id) -> bool {
        self.0.contains(&node)
    }
}
