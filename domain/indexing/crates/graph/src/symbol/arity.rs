//! Of how many type parameters a generic declaration is: `Policy` and `Policy<T>` are two.

use std::{collections::HashMap, sync::Arc};

use lang::{
    DeclarationId, Language,
    unit::{LocalMap, locals::Space},
};

use crate::file::Files;

/// Of each generic declaration, how many type parameters it has, where that tells it from another of its name.
pub(crate) struct ArityMap(HashMap<DeclarationId, usize>);

impl ArityMap {
    pub(crate) fn new(files: Files) -> Self {
        let language = |node: DeclarationId| -> Option<&Arc<Language>> {
            files.all[files.file_of(node) as usize].language.as_ref()
        };
        let mut arity = HashMap::new();
        for (node, space, _) in files.locals.iter().flat_map(LocalMap::names) {
            let counts =
                || language(node).is_some_and(|it| it.definition.modules.scope.types.arity);
            if space == Space::Type && counts() {
                *arity.entry(node).or_default() += 1;
            }
        }
        Self(arity)
    }

    /// Of how many others the type `node` is.
    pub(crate) fn of(&self, node: DeclarationId) -> usize {
        self.0.get(&node).copied().unwrap_or_default()
    }
}
