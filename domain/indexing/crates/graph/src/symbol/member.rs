//! The members of each type, by name.

use std::collections::HashMap;

use crate::file::Files;

/// What each type has, by its name there.
pub(crate) struct MemberMap<'a>(HashMap<(u32, &'a str), Vec<u32>>);

impl<'a> MemberMap<'a> {
    /// What is right inside each type, by its name there.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut members: HashMap<_, Vec<u32>> = HashMap::new();
        for node in files.nodes {
            let parent = node.parent.filter(|parent| files.nodes[*parent as usize].kind.is_type());
            if let Some(parent) = parent {
                members.entry((parent, node.name.as_str())).or_default().push(node.id);
            }
        }
        Self(members)
    }

    /// What the type `of` has by `name` itself.
    pub(crate) fn has<'s>(&'s self, of: u32, name: &'s str) -> &'s [u32] {
        self.0.get(&(of, name)).map_or(&[], Vec::as_slice)
    }
}
