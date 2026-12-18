//! Of how many type parameters a generic declaration is: `Policy` and `Policy<T>` are two.

use std::{collections::HashMap, sync::Arc};

use lang::{
    DeclarationId, Language,
    unit::{LocalMap, locals::Space},
};

use crate::unit::Units;

/// Of each generic declaration, how many type parameters it has, where that tells it from another of its name.
pub(crate) struct ArityMap(HashMap<DeclarationId, usize>);

impl ArityMap {
    pub(crate) fn new(units: Units) -> Self {
        let language = |node: DeclarationId| -> Option<&Arc<Language>> {
            units.files[units.file_of(node) as usize].language.as_ref()
        };
        let mut arity = HashMap::new();
        for (node, space, _) in units.locals.iter().flat_map(LocalMap::names) {
            let counts =
                || language(node).is_some_and(|it| it.definition.modules.scope.types.arity);
            if space == Space::Type && counts() {
                *arity.entry(node).or_default() += 1;
            }
        }
        Self(arity)
    }

    /// How many type parameters the type `node` has.
    pub(crate) fn of(&self, node: DeclarationId) -> usize {
        self.0.get(&node).copied().unwrap_or_default()
    }
}
