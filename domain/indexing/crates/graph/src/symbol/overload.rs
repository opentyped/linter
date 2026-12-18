//! Functions that have another of their name beside them.

use std::collections::{HashMap, HashSet};

use lang::Kind;

use crate::file::Files;

/// The functions that have another of their name beside them: which is called, the types of what is passed say.
pub(crate) struct Overloads(HashSet<u32>);

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(files: Files) -> Self {
        let mut by_name: HashMap<(u32, Option<u32>, &str), Vec<u32>> = HashMap::new();
        let called =
            files.nodes.iter().filter(|it| matches!(it.kind, Kind::Function | Kind::Method));
        for node in called {
            by_name.entry((node.file, node.parent, node.name.as_str())).or_default().push(node.id);
        }
        Self(by_name.into_values().filter(|all| all.len() > 1).flatten().collect())
    }

    /// Whether `node` is one of them.
    pub(crate) fn contains(&self, node: u32) -> bool {
        self.0.contains(&node)
    }
}
