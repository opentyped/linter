//! Functions that have another of their name beside them.

use std::collections::{HashMap, HashSet};

use lang::{DeclarationId, unit::declaration::Kind};

use crate::{FileId, unit::Units};

/// The functions that have another of their name beside them: which is called, the types of what is passed say.
pub(crate) struct Overloads(HashSet<DeclarationId>);

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(units: Units) -> Self {
        let mut by_name: HashMap<(FileId, Option<DeclarationId>, &str), Vec<DeclarationId>> =
            HashMap::new();
        let called = units
            .declarations
            .iter()
            .filter(|it| matches!(it.syntax.kind, Kind::Function | Kind::Method));
        for node in called {
            let at = (node.file, node.syntax.parent, node.syntax.name.as_str());
            by_name.entry(at).or_default().push(node.id);
        }
        Self(by_name.into_values().filter(|all| all.len() > 1).flatten().collect())
    }

    /// Whether `node` is one of them.
    pub(crate) fn contains(&self, node: DeclarationId) -> bool {
        self.0.contains(&node)
    }
}
