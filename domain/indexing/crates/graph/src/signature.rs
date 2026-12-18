//! The signatures of a file's declarations, their types looked up: what a function takes and
//! makes, and the type a member is of.

use std::{collections::HashMap, ops::Range};

use lang::{Kind, Named, Node, Part, Path, Types};

use crate::{
    Name, Target, name::is_letter, resolve::Resolver, resolve::Role, resolve::Site,
    symbol::Declaration,
};

/// The types the signatures of one file's declarations name, looked up: those of parameters and
/// what is returned, the owner of each member, and the parameters whose type is outside.
pub(crate) struct Signatures {
    /// The type of the project each part names: the declaration, the part, the type.
    pub(crate) types: Vec<(u32, Part, u32)>,
    /// The type each member is of: the member, then the type.
    pub(crate) owners: Vec<(u32, u32)>,
    /// The parameters whose type names nothing of the project: the declaration, which one.
    pub(crate) outside: Vec<(u32, usize)>,
}

/// The types of the project among `types`, each with where.
fn named(index: &Resolver, types: &Types) -> Vec<(u32, Part, u32)> {
    let named = types.named.iter();
    named.filter_map(|one| Some((one.node, one.part, kind(index, one.node, &one.name)?))).collect()
}

/// The parameters in the file at `at` whose type is known to name nothing of the project:
/// the node, and which of its parameters.
fn outside(index: &Resolver, at: u32, types: &Types) -> Vec<(u32, usize)> {
    let file = &index.table.files.all[at as usize];
    let Some(language) = &file.language else { return Vec::new() };
    let named = &index.table.files.names[at as usize].named;
    let site = Site::new(Declaration::of(&index.table, file.nodes.start), language);
    let roots = &language.imports().roots;
    let ours = |named: &Named| {
        let Some(found) = index.find(site, named) else { return false };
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
fn owners(index: &Resolver, at: u32) -> Vec<(u32, u32)> {
    let mut owners: HashMap<u32, u32> = HashMap::new();
    for node in index.table.files.nodes_of(&index.table.files.all[at as usize]) {
        let parent = node.parent.map(|parent| &index.table.files.nodes[parent as usize]);
        let owner = match parent {
            _ if node.kind == Kind::Impl => kind(index, node.id, &node.name),
            Some(parent) if parent.kind.is_type() => Some(parent.id),
            // A field some languages have a method declare is its type's.
            Some(parent) if parent.kind == Kind::Impl || node.kind == Kind::Field => {
                owners.get(&parent.id).copied()
            }
            _ => node.signature.of.as_ref().and_then(|of| kind(index, node.id, of)),
        };
        owners.extend(owner.map(|owner| (node.id, owner)));
    }
    owners.into_iter().collect()
}

/// The type of the project called `name` at `node`.
fn kind(index: &Resolver, node: u32, name: &str) -> Option<u32> {
    let language = index.table.files.all[index.table.file(node) as usize].language.as_ref()?;
    let site =
        Site { role: Role::Type, ..Site::new(Declaration::of(&index.table, node), language) };
    let (name, rooted) = site.language.imports().unrooted(name);
    let path = Path { text: name.to_owned(), member: None, rooted };
    let (Name { text, .. }, lead) = index.look(site, &path)?;
    // What is in a type that is not known is not that type: `Wallet.Kind` is no `Wallet`.
    let qualified = |node: &Node| {
        let rest = text.strip_suffix(node.name.as_str());
        rest.is_some_and(|rest| !rest.ends_with(is_letter))
    };
    let node = &index.table.files.nodes[u32::from(lead.declaration()?) as usize];
    Some(node.id).filter(|_| node.kind.is_type() && qualified(node))
}

impl Signatures {
    /// Those of the file at `at`, whose declarations name `types`, looked up by `index`.
    pub(crate) fn of(index: &Resolver, at: u32, types: &Types) -> Self {
        let (owners, outside) = (owners(index, at), outside(index, at, types));
        Self { types: named(index, types), owners, outside }
    }
}
