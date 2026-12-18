//! Of how many type parameters a generic declaration is: `Policy` and `Policy<T>` are two.

use std::{collections::HashMap, sync::Arc};

use lang::{Language, Space};

use super::Id;
use crate::file::Files;

/// Of each generic declaration, how many type parameters it has, where that tells it from another of its name.
pub(crate) struct ArityMap(HashMap<Id, usize>);

impl ArityMap {
    pub(crate) fn new(files: Files) -> Self {
        let language = |node: Id| -> Option<&Arc<Language>> {
            files.all[files.file_of(node) as usize].language.as_ref()
        };
        let mut arity = HashMap::new();
        for (node, space, _) in files.names.iter().flat_map(|one| one.locals.keys()) {
            let node = Id::from(*node);
            let counts =
                || language(node).is_some_and(|it| it.definition.imports.scope.types.arity);
            if *space == Space::Type && counts() {
                *arity.entry(node).or_default() += 1;
            }
        }
        Self(arity)
    }

    /// Of how many others the type `node` is.
    pub(crate) fn of(&self, node: Id) -> usize {
        self.0.get(&node).copied().unwrap_or_default()
    }
}
