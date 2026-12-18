//! The types a file's signatures write, looked up: what a function takes and makes, and the type
//! a member is of.

use std::collections::HashMap;

use lang::{DeclarationId, Kind, Path, Span};

use crate::{
    Name, Node, Reference, Target,
    name::is_letter,
    named::Named,
    resolve::{Resolver, Role, Site, look},
    symbol::Declaration,
};

/// Which part of a declaration has a type.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    /// This one of its parameters.
    Param(usize),
    /// What it returns.
    Returns,
}

/// The types the signatures of one file's declarations name, looked up: those of parameters and
/// what is returned, the owner of each member, and the parameters whose type is outside.
pub(crate) struct Typed {
    /// The type of the project each part names: the declaration, the part, the type.
    pub(crate) types: Vec<(DeclarationId, Part, DeclarationId)>,
    /// The type each member is of: the member, then the type.
    pub(crate) owners: Vec<(DeclarationId, DeclarationId)>,
    /// The parameters whose type names nothing of the project: the declaration, which one.
    pub(crate) outside: Vec<(DeclarationId, usize)>,
}

/// The types of the project the signatures of `nodes` name, each with where.
fn named(resolver: &Resolver, nodes: &[Node]) -> Vec<(DeclarationId, Part, DeclarationId)> {
    let mut named = Vec::new();
    for node in nodes {
        let (id, signature) = (node.id, &node.declaration.signature);
        let params = signature.params.iter().enumerate();
        let params = params.filter_map(|(at, param)| Some((Part::Param(at), param.of.as_ref()?)));
        let parts =
            signature.makes.as_ref().map(|makes| (Part::Returns, makes)).into_iter().chain(params);
        named.extend(parts.filter_map(|(part, name)| Some((id, part, kind(resolver, id, name)?))));
    }
    named
}

/// The parameters in the file at `at` whose type is known to name nothing of the project, by
/// `found`, what each name the file writes is: the node, and which of its parameters.
fn outside(
    resolver: &Resolver,
    at: u32,
    found: &[Option<Reference>],
) -> Vec<(DeclarationId, usize)> {
    let Some(language) = &resolver.files.all[at as usize].language else { return Vec::new() };
    let named = Named::all(&resolver.files.names[at as usize]);
    let roots = &language.definition.imports.roots;
    let ours = |found: &Option<Reference>| {
        let Some(found) = found else { return false };
        let imports = &language.definition.imports;
        let start = imports.split(&found.name.text, &imports.separator);
        let rooted = start.first().is_some_and(|start| roots.contains_key(start));
        matches!(found.target, Target::File(_)) || (found.target == Target::Unknown && rooted)
    };
    let outside = |span: &Span| {
        let first = named.partition_point(|named| named.point().byte < span.start);
        let within = named[first..].iter().zip(&found[first..]);
        !within.take_while(|(named, _)| named.point().byte < span.end).any(|(_, found)| ours(found))
    };
    let nodes = resolver.files.nodes_of(&resolver.files.all[at as usize]);
    let params = nodes.iter().flat_map(|node| {
        node.declaration
            .signature
            .params
            .iter()
            .enumerate()
            .map(move |(param, one)| (node, param, one))
    });
    let written =
        params.filter_map(|(node, param, one)| Some((node.id, param, one.written.as_ref()?.span?)));
    written.filter(|(.., span)| outside(span)).map(|(node, param, _)| (node, param)).collect()
}

/// The types of the project that what is in the file at `at` is a member of.
fn owners(resolver: &Resolver, at: u32) -> Vec<(DeclarationId, DeclarationId)> {
    let mut owners: HashMap<DeclarationId, DeclarationId> = HashMap::new();
    for node in resolver.files.nodes_of(&resolver.files.all[at as usize]) {
        let (id, parent) = (node.id, node.declaration.parent);
        let parent = parent.map(|parent| (parent, resolver.files.node(parent)));
        let owner = match parent {
            _ if node.declaration.kind == Kind::Impl => kind(resolver, id, &node.declaration.name),
            Some((parent, of)) if of.declaration.kind.is_type() => Some(parent),
            // A field some languages have a method declare is its type's.
            Some((parent, of))
                if of.declaration.kind == Kind::Impl || node.declaration.kind == Kind::Field =>
            {
                owners.get(&parent).copied()
            }
            _ => node.declaration.signature.owner.as_ref().and_then(|of| kind(resolver, id, of)),
        };
        owners.extend(owner.map(|owner| (id, owner)));
    }
    owners.into_iter().collect()
}

/// The type of the project called `name` at `node`.
fn kind(resolver: &Resolver, node: DeclarationId, name: &str) -> Option<DeclarationId> {
    let files = resolver.files;
    let language = files.all[files.file_of(node) as usize].language.as_ref()?;
    let site = Site { role: Role::Type, ..Site::new(Declaration::of(files, node), language) };
    let (name, rooted) = site.language.definition.imports.unrooted(name);
    let path = Path { text: name.to_owned(), member: None, rooted };
    let (Name { text, .. }, lead) = look(resolver, site, &path)?;
    // What is in a type that is not known is not that type: `Wallet.Kind` is no `Wallet`.
    let qualified = |node: &Node| {
        let rest = text.strip_suffix(node.declaration.name.as_str());
        rest.is_some_and(|rest| !rest.ends_with(is_letter))
    };
    let id = lead.declaration()?;
    let node = files.node(id);
    Some(id).filter(|_| node.declaration.kind.is_type() && qualified(node))
}

impl Typed {
    /// Those of the file at `at`, looked up by `resolver`, which found what each name the file
    /// writes is.
    pub(crate) fn of(resolver: &Resolver, at: u32, found: &[Option<Reference>]) -> Self {
        let (owners, outside) = (owners(resolver, at), outside(resolver, at, found));
        let nodes = resolver.files.nodes_of(&resolver.files.all[at as usize]);
        Self { types: named(resolver, nodes), owners, outside }
    }
}
