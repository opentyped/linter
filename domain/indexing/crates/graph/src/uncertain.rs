//! Unresolved references can rule out a unique call site, but cannot establish one.
use std::collections::{HashMap, HashSet};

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
    let mut calls = HashMap::new();
    for site in graph.references_of(file).iter().filter(|site| !site.test && !site.imported) {
        if matches!(site.target, Target::Unknown | Target::Several(_)) {
            names.insert(last_name(&site.name.text));
        } else if site.called {
            let key = (site.from, site.line, last_name(&site.name.text));
            *calls.entry(key).or_insert(0_usize) += 1;
        }
    }
    // Each edge accounts for one occurrence. Another selector on the same line can be unlinked.
    for piece in &file.pieces {
        if piece.shape != Shape::Call
            || piece.attribute
            || graph.declarations[piece.declaration.index()].test
        {
            continue;
        }
        let name = last_name(&piece.text);
        let key = (piece.declaration, piece.lines.first, name);
        match calls.get_mut(&key) {
            Some(remaining) if *remaining > 0 => *remaining -= 1,
            _ => {
                names.insert(name);
            }
        }
    }
}

fn last_name(text: &str) -> &str {
    text.rsplit(['.', ':', '>', '\\']).next().unwrap_or_default()
}
