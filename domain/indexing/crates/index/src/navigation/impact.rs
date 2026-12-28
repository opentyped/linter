//! Downstream uses at the requested depth and affected test files across packages.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use graph::Kind;
use store::Declaration;

use super::{Item, expand};
use crate::Index;

pub(super) fn answer(index: &Index, targets: &[String], depth: u32) -> Result<Vec<Item>> {
    let expand::Selection { items: selected, mut roots } = expand::resolve(index, targets)?;
    include_files(index, &selected, &mut roots)?;
    let mut items = consumers(index, &roots, depth)?;
    affected(index, &selected, &mut items)?;
    expand::possible(index, &roots, &mut items)?;
    let selected: BTreeSet<_> = selected.into_iter().map(|item| item.target).collect();
    items.retain(|item| !selected.contains(&item.target));
    Ok(expand::unique(items))
}

/// A line outside a symbol can still affect users of the enclosing file.
fn include_files(index: &Index, selected: &[Item], roots: &mut Vec<Declaration>) -> Result<()> {
    for item in selected {
        if item.line.is_some()
            && !roots
                .iter()
                .any(|d| d.path == item.path && (d.kind == Kind::File || d.place() == item.target))
        {
            let file = index.store.declarations().find_in_file(&item.path)?;
            roots.extend(file.into_iter().find(|d| d.kind == Kind::File));
        }
    }
    Ok(())
}

fn affected(index: &Index, selected: &[Item], items: &mut Vec<Item>) -> Result<()> {
    let paths: BTreeSet<_> = selected.iter().map(|item| item.path.clone()).collect();
    let paths = paths.into_iter().collect::<Vec<_>>();
    let mut tests: BTreeSet<_> =
        items.iter().filter(|item| item.role == "test").map(|item| item.path.clone()).collect();
    for path in index.store.dependents().find_tests(&paths)? {
        if tests.insert(path.clone()) {
            items.push(Item::file(&path, "test"));
        }
    }
    Ok(())
}

/// A consumer reached from multiple selections belongs at its shortest distance.
fn consumers(index: &Index, roots: &[Declaration], depth: u32) -> Result<Vec<Item>> {
    let selected = |one: &Declaration| roots.iter().any(|d| d.id == one.id || d.holds(one));
    let mut nearest = BTreeMap::new();
    for root in roots {
        for found in index.store.dependents().find_of(root, depth)? {
            let one = found.declaration;
            if one.kind == Kind::Impl || selected(&one) {
                continue;
            }
            let entry = nearest.entry(one.id).or_insert((found.depth, one));
            entry.0 = entry.0.min(found.depth);
        }
    }
    let mut ordered: Vec<_> = nearest.into_values().collect();
    ordered.sort_by_key(|(distance, one)| (*distance, one.id));
    Ok(ordered
        .into_iter()
        .map(|(_, one)| Item::declaration(&one, if one.test { "test" } else { "consumer" }))
        .collect())
}
