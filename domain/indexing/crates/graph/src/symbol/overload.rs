//! Functions that have another of their name beside them.

use std::collections::{HashMap, HashSet};

use lang::{DeclarationId, definition::scope::Overload, unit::declaration::Kind};

use super::ImportMap;
use crate::{Declaration, FileId, unit::Units};

/// Same-name callables that compete for a call, or describe a single implementation.
#[derive(Default)]
pub(crate) struct Overloads {
    ambiguous: HashSet<DeclarationId>,
    hidden: HashSet<DeclarationId>,
}

impl Overloads {
    /// Of each function, whether another of its name is beside it.
    pub(crate) fn new(units: Units, imports: &ImportMap) -> Self {
        let checks = OverloadCheck { units, imports };
        let mut result = Self::default();
        for group in groups(units.declarations) {
            result.record(&checks, group);
        }
        result
    }

    fn record(&mut self, checks: &OverloadCheck, mut group: Vec<DeclarationId>) {
        // Type::method selects an inherent method before any trait implementation.
        if group.iter().any(|id| !checks.trait_method(*id)) {
            self.hidden.extend(group.extract_if(.., |id| checks.trait_method(*id)));
        }
        match group.as_slice() {
            [] | [_] => {}
            [earlier @ .., last] if checks.implementation(*last, earlier) => {
                self.hidden.extend(earlier);
            }
            _ => self.ambiguous.extend(group),
        }
    }

    /// Whether a more specific declaration owns this name in a direct lookup.
    pub(super) fn hidden(&self, node: DeclarationId) -> bool {
        self.hidden.contains(&node)
    }

    /// Whether choosing a declaration would require overload resolution.
    pub(crate) fn contains(&self, node: DeclarationId) -> bool {
        self.ambiguous.contains(&node)
    }
}

/// Separate impl blocks can contribute methods to the same type.
#[derive(PartialEq, Eq, Hash)]
enum Owner<'a> {
    Scope(Option<DeclarationId>),
    Impl(Option<DeclarationId>, &'a str),
}

/// Callables in the same file with the same owner and name, in source order.
fn groups(declarations: &[Declaration]) -> impl Iterator<Item = Vec<DeclarationId>> {
    let mut by_name: HashMap<(FileId, Owner<'_>, &str), Vec<DeclarationId>> = HashMap::new();
    let called =
        declarations.iter().filter(|it| matches!(it.syntax.kind, Kind::Function | Kind::Method));
    for node in called {
        let parent = node.syntax.parent;
        let owner = match parent.map(|id| &declarations[id.index()].syntax) {
            Some(p) if p.kind == Kind::Impl => Owner::Impl(p.parent, &p.name),
            _ => Owner::Scope(parent),
        };
        let at = (node.file, owner, node.syntax.name.as_str());
        by_name.entry(at).or_default().push(node.id);
    }
    by_name.into_values().filter(|all| all.len() > 1)
}

/// Signature groups are checked against the bindings visible in their file.
struct OverloadCheck<'a> {
    units: Units<'a>,
    imports: &'a ImportMap<'a>,
}

impl OverloadCheck<'_> {
    fn trait_method(&self, id: DeclarationId) -> bool {
        let Some(parent) = self.units.declaration(id).syntax.parent else { return false };
        let owner = &self.units.declaration(parent).syntax;
        owner.kind == Kind::Impl && !owner.signature.implements.is_empty()
    }

    /// Only a plain final definition can implement the preceding signatures.
    fn implementation(&self, last: DeclarationId, earlier: &[DeclarationId]) -> bool {
        let file = self.units.file(last);
        let rule = file
            .language
            .as_ref()
            .and_then(|lang| lang.definition.modules.scope.overload(&file.path));
        let Some(rule) = rule else { return false };
        self.signatures(last, earlier).is_some_and(|first| self.imported(first, rule))
    }

    /// The first signature represents the group only if all agree on decorator and kind.
    fn signatures(&self, last: DeclarationId, earlier: &[DeclarationId]) -> Option<DeclarationId> {
        let units = self.units;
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
    fn imported(&self, first: DeclarationId, rule: &Overload) -> bool {
        let units = self.units;
        let signature = &units.declaration(first).syntax;
        let [attribute] = signature.attributes.as_slice() else { return false };
        let Some((name, member)) = binding(rule, attribute) else { return false };
        let root = units.root(units.file_of(first));
        let given = self.imports.given(root, name);
        let [import] = given.as_slice() else { return false };
        import.source.path.line < signature.lines.first
            && import.name.text == rule.module
            && import.name.member.as_deref() == member
            && !self.shadowed(first, name, root)
    }

    fn shadowed(&self, first: DeclarationId, name: &str, root: DeclarationId) -> bool {
        let units = self.units;
        let Some(parent) = units.declaration(first).syntax.parent else { return true };
        let shadows = |node: &Declaration| {
            node.syntax.name == name
                && (node.syntax.parent == Some(root) || node.syntax.parent == Some(parent))
        };
        (parent != root && !self.imports.given(parent, name).is_empty())
            || units.declarations_of(units.file(first)).iter().any(shadows)
    }
}

fn binding<'a>(rule: &'a Overload, attribute: &str) -> Option<(&'a str, Option<&'a str>)> {
    if attribute == rule.name {
        return Some((&rule.name, Some(&rule.name)));
    }
    let (module, name) = attribute.rsplit_once('.')?;
    (module == rule.module && name == rule.name).then_some((&rule.module, None))
}
