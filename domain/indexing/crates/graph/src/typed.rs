//! The types declarations are of: what a function takes and makes, what a method is a member of.

use std::{collections::HashMap, ops::Range};

use lang::{Kind, Named, Node, Part, Path, Space, Types};

use crate::{
    Graph, Spelled, Target,
    found::Found,
    index::Index,
    scope::{Scope, Site, Wanted},
    words::is_letter,
};

/// The types of a file's declarations, looked up.
pub(crate) struct Known {
    types: Vec<(u32, Part, u32)>,
    owners: Vec<(u32, u32)>,
    outside: Vec<(u32, usize)>,
}

/// Looks the types of declarations up.
pub(crate) struct Typing<'i, 'a> {
    pub(crate) index: &'i Index<'a>,
}

impl Typing<'_, '_> {
    /// What is known of `types`, those of declarations in the file at `at`.
    pub(crate) fn known(&self, at: u32, types: &Types) -> Known {
        let (owners, outside) = (self.owners(at), self.outside(at, types));
        Known { types: self.types(types), owners, outside }
    }

    /// The types of the project among `types`, each with where.
    fn types(&self, types: &Types) -> Vec<(u32, Part, u32)> {
        let named = types.named.iter();
        named
            .filter_map(|one| Some((one.node, one.part, self.kind(one.node, &one.name)?)))
            .collect()
    }

    /// The parameters in the file at `at` whose type is known to name nothing of the project:
    /// the node, and which of its parameters.
    fn outside(&self, at: u32, types: &Types) -> Vec<(u32, usize)> {
        let file = &self.index.code.graph.files[at as usize];
        let Some(language) = &file.language else { return Vec::new() };
        let named = &self.index.code.names[at as usize].named;
        let site = Site::new(Scope::of(&self.index.code, file.nodes.start), language);
        let roots = &language.imports().roots;
        let ours = |named: &Named| {
            let Some(found) = self.index.find(site, named) else { return false };
            let imports = &language.imports();
            let start = imports.split(&found.name.text, &imports.separator);
            let rooted = start.first().is_some_and(|start| roots.contains_key(start));
            matches!(found.target, Target::File(_)) || (found.target == Target::Unknown && rooted)
        };
        let outside = |bytes: &Range<usize>| {
            let first = named.partition_point(|named| named.at < bytes.start);
            !named[first..].iter().take_while(|named| named.at < bytes.end).any(ours)
        };
        let outside = types.params.iter().filter(|(.., bytes)| outside(bytes));
        outside.map(|(node, param, _)| (*node, *param)).collect()
    }

    /// The types of the project that what is in the file at `at` is a member of.
    fn owners(&self, at: u32) -> Vec<(u32, u32)> {
        let mut owners: HashMap<u32, u32> = HashMap::new();
        for node in self.index.code.graph.nodes_of(&self.index.code.graph.files[at as usize]) {
            let parent = node.parent.map(|parent| &self.index.code.graph.nodes[parent as usize]);
            let owner = match parent {
                _ if node.kind == Kind::Impl => self.kind(node.id, &node.name),
                Some(parent) if parent.kind.is_type() => Some(parent.id),
                // A field some languages have a method declare is its type's.
                Some(parent) if parent.kind == Kind::Impl || node.kind == Kind::Field => {
                    owners.get(&parent.id).copied()
                }
                _ => node.signature.of.as_ref().and_then(|of| self.kind(node.id, of)),
            };
            owners.extend(owner.map(|owner| (node.id, owner)));
        }
        owners.into_iter().collect()
    }

    /// The type of the project called `name` at `node`.
    fn kind(&self, node: u32, name: &str) -> Option<u32> {
        let file = &self.index.code.graph.files[self.index.code.file(node) as usize];
        let site = Site {
            wanted: Wanted::Name(Space::Type),
            ..Site::new(Scope::of(&self.index.code, node), file.language.as_ref()?)
        };
        let (name, rooted) = site.language.imports().unrooted(name);
        let path = Path { text: name.to_owned(), member: None, rooted };
        let (Spelled { text, .. }, Found { to, .. }) = self.index.look(site, &path)?;
        // What is in a type that is not known is not that type: `Wallet.Kind` is no `Wallet`.
        let whole = |node: &Node| {
            let rest = text.strip_suffix(node.name.as_str());
            rest.is_some_and(|rest| !rest.ends_with(is_letter))
        };
        let node = &self.index.code.graph.nodes[to? as usize];
        Some(node.id).filter(|_| node.kind.is_type() && whole(node))
    }
}

impl Known {
    /// Writes what it knows of the types of declarations in one file into `graph`.
    pub(crate) fn write(self, graph: &mut Graph) {
        for (node, part, of) in self.types {
            let signature = &mut graph.nodes[node as usize].signature;
            match part {
                Part::Param(param) => signature.params[param].of = Some(of),
                Part::Returns => signature.makes = Some(of),
            }
        }
        for (node, param) in self.outside {
            graph.nodes[node as usize].signature.params[param].outside = true;
        }
        graph.own(self.owners);
    }
}
