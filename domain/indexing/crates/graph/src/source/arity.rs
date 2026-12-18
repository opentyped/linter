//! Of how many type parameters a generic declaration is: `Policy` and `Policy<T>` are two.

use std::{collections::HashMap, sync::Arc};

use lang::{Language, Names, Space};

use super::Files;

/// Of each generic declaration, how many type parameters it has, where that tells it from another of its name.
pub(crate) struct ArityMap(HashMap<u32, usize>);

impl ArityMap {
    pub(crate) fn new(files: Files, names: &[Names]) -> Self {
        let language = |node: u32| -> Option<&Arc<Language>> {
            let file = files.nodes[node as usize].file;
            files.all[file as usize].language.as_ref()
        };
        let mut arity = HashMap::new();
        for (node, space, _) in names.iter().flat_map(|one| one.locals.keys()) {
            let counts = || language(*node).is_some_and(|it| it.imports().scope.types.arity);
            if *space == Space::Type && counts() {
                *arity.entry(*node).or_default() += 1;
            }
        }
        Self(arity)
    }

    /// Of how many others the type `node` is.
    pub(crate) fn of(&self, node: u32) -> usize {
        self.0.get(&node).copied().unwrap_or_default()
    }
}
