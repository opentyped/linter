//! Functions that have another of their name beside them.

use std::collections::{HashMap, HashSet};

use lang::{DeclarationId, definition::scope::Overload, unit::declaration::Kind};

use super::ImportMap;
use crate::{Declaration, FileId, unit::Units};

/// Same-name callables that compete for a call, or describe a single implementation.
#[derive(Default)]
pub(crate) struct Overloads {
    ambiguous: HashSet<DeclarationId>,
    signatures: HashSet<DeclarationId>,
}

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(units: Units, imports: &ImportMap) -> Self {
        let mut result = Self::default();
        for group in groups(units.declarations) {
            let [earlier @ .., last] = group.as_slice() else { continue };
            if implementation(units, imports, *last, earlier) {
                result.signatures.extend(earlier);
            } else {
                result.ambiguous.extend(group);
            }
        }
        result
    }

    /// Whether lookup should leave this signature to its implementation.
    pub(super) fn signature(&self, node: DeclarationId) -> bool {
        self.signatures.contains(&node)
    }

    /// Whether choosing a declaration would require overload resolution.
    pub(crate) fn contains(&self, node: DeclarationId) -> bool {
        self.ambiguous.contains(&node)
    }
}

/// Callables that share a name in the same declaration and file, in source order.
fn groups(declarations: &[Declaration]) -> impl Iterator<Item = Vec<DeclarationId>> {
    let mut by_name: HashMap<(FileId, Option<DeclarationId>, &str), Vec<DeclarationId>> =
        HashMap::new();
    let called =
        declarations.iter().filter(|it| matches!(it.syntax.kind, Kind::Function | Kind::Method));
    for node in called {
        let at = (node.file, node.syntax.parent, node.syntax.name.as_str());
        by_name.entry(at).or_default().push(node.id);
    }
    by_name.into_values().filter(|all| all.len() > 1)
}

/// Only a plain final definition can implement the preceding signatures.
fn implementation(
    units: Units,
    imports: &ImportMap,
    last: DeclarationId,
    earlier: &[DeclarationId],
) -> bool {
    let file = units.file(last);
    let rule =
        file.language.as_ref().and_then(|lang| lang.definition.modules.scope.overload(&file.path));
    let Some(rule) = rule else { return false };
    signatures(units, last, earlier).is_some_and(|first| imported(units, imports, first, rule))
}

/// The first signature represents the group only if all agree on decorator and kind.
fn signatures(
    units: Units,
    last: DeclarationId,
    earlier: &[DeclarationId],
) -> Option<DeclarationId> {
    let &first = earlier.first()?;
    let body = &units.declaration(last).syntax;
    let parent = units.declaration(body.parent?).syntax.kind;
    let signature = &units.declaration(first).syntax;
    let agrees = |&id| {
        let other = &units.declaration(id).syntax;
        other.kind == body.kind && other.attributes == signature.attributes
    };
    let plain = body.attributes.is_empty() && matches!(parent, Kind::File | Kind::Class);
    (plain && earlier.iter().all(agrees)).then_some(first)
}

/// The decorator may be imported directly or through its module.
fn imported(units: Units, imports: &ImportMap, first: DeclarationId, rule: &Overload) -> bool {
    let signature = &units.declaration(first).syntax;
    let [attribute] = signature.attributes.as_slice() else { return false };
    let Some((name, member)) = binding(rule, attribute) else { return false };
    let root = units.root(units.file_of(first));
    let given = imports.given(root, name);
    let [import] = given.as_slice() else { return false };
    import.point.line < signature.lines.first
        && import.name.text == rule.module
        && import.name.member.as_deref() == member
        && !shadowed(units, imports, first, name)
}

fn binding<'a>(rule: &'a Overload, attribute: &str) -> Option<(&'a str, Option<&'a str>)> {
    if attribute == rule.name {
        return Some((&rule.name, Some(&rule.name)));
    }
    let (module, name) = attribute.rsplit_once('.')?;
    (module == rule.module && name == rule.name).then_some((&rule.module, None))
}

fn shadowed(units: Units, imports: &ImportMap, first: DeclarationId, name: &str) -> bool {
    let root = units.root(units.file_of(first));
    let Some(parent) = units.declaration(first).syntax.parent else { return true };
    let shadows = |node: &Declaration| {
        node.syntax.name == name
            && (node.syntax.parent == Some(root) || node.syntax.parent == Some(parent))
    };
    (parent != root && !imports.given(parent, name).is_empty())
        || units.declarations_of(units.file(first)).iter().any(shadows)
}
