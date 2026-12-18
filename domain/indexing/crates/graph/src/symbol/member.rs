//! The members of each type, by name.

use std::collections::HashMap;

use lang::Declaration;

use super::Id;
use crate::file::Files;

/// What each type has, by its name there.
pub(crate) struct MemberMap<'a>(HashMap<(Id, &'a str), Vec<Id>>);

impl<'a> MemberMap<'a> {
    /// What is right inside each type, by its name there.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut members: HashMap<_, Vec<Id>> = HashMap::new();
        for node in files.nodes {
            let Declaration { parent, name, .. } = &node.declaration;
            let parent = parent.map(Id::from);
            let parent = parent.filter(|parent| files.node(*parent).declaration.kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, name.as_str())).or_default().push(Id::of(node));
            }
        }
        Self(members)
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has<'s>(&'s self, of: Id, name: &'s str) -> &'s [Id] {
        self.0.get(&(of, name)).map_or(&[], Vec::as_slice)
    }
}
