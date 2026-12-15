//! What a type has from those it extends.

use std::collections::HashSet;

use lang::{Path, Space};

use crate::index::{Index, Site};

/// What a name is among what a type inherits.
pub(crate) enum Above {
    Is(u32),
    /// Something it extends is not here, and may have it.
    Unknown,
    Nothing,
}

impl Index<'_> {
    /// What `name` is of what the types around `node` inherit, the innermost first.
    pub(crate) fn above(&self, node: u32, name: &str) -> Above {
        let around = self.upward(&self.graph.nodes[node as usize]);
        for of in around.filter(|node| node.kind.is_type()) {
            match self.inherits(of.id, name, &mut HashSet::new()) {
                Above::Nothing => {}
                found => return found,
            }
        }
        Above::Nothing
    }

    /// What `name` is of what the type `of` inherits.
    pub(crate) fn inherits(&self, of: u32, name: &str, seen: &mut HashSet<u32>) -> Above {
        if !seen.insert(of) {
            return Above::Nothing;
        }
        let node = &self.graph.nodes[of as usize];
        let file = &self.graph.files[node.file as usize];
        let (Some(language), Some(parent)) = (&file.language, node.parent) else {
            return Above::Nothing;
        };
        let mut unknown = false;
        for above in &node.signature.implements {
            let above = language.imports().plain(above.split('(').next().unwrap_or_default());
            let (text, rooted) = language.imports().unrooted(above.trim());
            let path = Path { text: text.to_owned(), member: None, rooted };
            // What it extends is said outside it.
            let site = Site { file, language, node: parent, at: 0, space: Some(Space::Type) };
            let above = self.look(site, &path).and_then(|(_, found)| found.to);
            let above = above.filter(|above| self.graph.nodes[*above as usize].kind.is_type());
            let Some(above) = above else {
                unknown = true;
                continue;
            };
            if let Some(own) = self.has(above, name) {
                return Above::Is(own);
            }
            match self.inherits(above, name, seen) {
                Above::Nothing => {}
                Above::Unknown => unknown = true,
                found @ Above::Is(_) => return found,
            }
        }
        if unknown { Above::Unknown } else { Above::Nothing }
    }
}
