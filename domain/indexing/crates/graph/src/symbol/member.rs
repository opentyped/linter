//! The members of each type, by name.

use std::collections::HashMap;

use lang::DeclarationId;

use super::Overloads;
use crate::unit::Units;

/// What each type has, by its name there.
pub(crate) struct MemberMap<'a>(HashMap<(DeclarationId, &'a str), Vec<DeclarationId>>);

impl<'a> MemberMap<'a> {
    /// What is right inside each type, by its name there.
    pub(crate) fn new(units: Units<'a>, overloads: &Overloads) -> Self {
        let mut members: HashMap<_, Vec<DeclarationId>> = HashMap::new();
        for node in units.declarations {
            if overloads.signature(node.id) {
                continue;
            }
            let lang::Declaration { parent, name, .. } = &node.syntax;
            let parent = parent.map(DeclarationId::from);
            let parent = parent.filter(|parent| units.declaration(*parent).syntax.kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, name.as_str())).or_default().push(node.id);
            }
        }
        Self(members)
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has<'s>(&'s self, of: DeclarationId, name: &'s str) -> &'s [DeclarationId] {
        self.0.get(&(of, name)).map_or(&[], Vec::as_slice)
    }
}
