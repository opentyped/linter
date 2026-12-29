//! Unresolved references can rule out a unique call site, but cannot establish one.
use std::collections::{BTreeSet, HashMap, HashSet};

use crate::{File, Graph, Shape, Target};

/// Unresolved production names grouped by language.
pub struct Unresolved<'a> {
    names: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> From<&'a Graph> for Unresolved<'a> {
    fn from(graph: &'a Graph) -> Self {
        let mut names = HashMap::new();
        for file in graph.files.iter().filter(|file| !file.test) {
            let Some(language) = &file.language else { continue };
            let group = names.entry(language.definition.name.as_str()).or_default();
            unresolved_names(graph, file, group);
        }
        Self { names }
    }
}

impl Unresolved<'_> {
    /// Whether a declaration in this file could have additional unlinked uses.
    #[must_use]
    pub fn may_name(&self, file: &File, name: &str) -> bool {
        let Some(language) = &file.language else { return true };
        file.broken.is_some()
            || self
                .names
                .get(language.definition.name.as_str())
                .is_some_and(|names| names.contains(name))
    }
}

fn unresolved_names<'a>(graph: &'a Graph, file: &'a File, names: &mut HashSet<&'a str>) {
    let mut calls = BTreeSet::new();
    for site in graph.references_of(file).iter().filter(|site| !site.test && !site.imported) {
        if matches!(site.target, Target::Unknown | Target::Several(_) | Target::File { .. }) {
            names.insert(last_name(&site.name.text));
        } else if site.called
            && let Some(span) = site.span
        {
            calls.insert((site.from, span.start));
        }
    }
    // Consume nested calls first. An alias can change the name, never the source position.
    for piece in file.pieces.iter().rev() {
        let owner = piece.declaration;
        if piece.shape != Shape::Call || piece.attribute || graph.declarations[owner.index()].test {
            continue;
        }
        let range = (owner, piece.span.start)..(owner, piece.span.end);
        if let Some(&known) = calls.range(range).next() {
            calls.remove(&known);
        } else {
            names.insert(last_name(&piece.text));
        }
    }
}

fn last_name(text: &str) -> &str {
    text.rsplit(['.', ':', '>', '\\']).next().unwrap_or_default()
}
