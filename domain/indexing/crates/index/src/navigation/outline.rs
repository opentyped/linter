//! Browse indexed paths and declarations in repository and source order.
use std::collections::HashSet;

use anyhow::Result;
use graph::Kind;
use store::{Declaration, Directory, File};

use super::Item;
use crate::Index;

pub(super) fn answer(
    index: &Index,
    targets: &[String],
    kind: Option<&str>,
    depth: Option<u32>,
) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    for target in targets {
        let path = target.trim().trim_start_matches("./").trim_end_matches('/');
        let path = if path == "." { "" } else { path };
        let files = index.store.files().find_under(&Directory::from(path.to_owned()))?;
        if files.is_empty() && !path.is_empty() {
            let selected = index.store.declarations().get_named(&path.replace("::", "."))?;
            items.extend(symbols(index, &selected.path, Some(&selected), kind, depth)?);
        } else if files.first().is_some_and(|f| f.path == path) {
            items.extend(symbols(index, path, None, kind, depth)?);
        } else {
            items.extend(directory(index, path, &files, kind, depth)?);
        }
    }
    let mut unique = HashSet::new();
    items.retain(|item| unique.insert((item.target.clone(), item.label.clone())));
    Ok(items)
}

fn directory(
    index: &Index,
    path: &str,
    files: &[File],
    kind: Option<&str>,
    depth: Option<u32>,
) -> Result<Vec<Item>> {
    let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
    let paths = matches!(kind, None | Some("file" | "directory"));
    let levels = depth.map_or(if paths { 1 } else { usize::MAX }, |n| n as usize);
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for file in files {
        let Some(relative) = file.path.strip_prefix(&prefix) else { continue };
        if matches!(kind, None | Some("directory")) {
            let parents = relative
                .match_indices('/')
                .take(levels)
                .filter_map(|(at, _)| file.path.get(..prefix.len() + at))
                .filter(|parent| seen.insert(*parent));
            items.extend(parents.map(|parent| Item::file(parent, "directory")));
        }
        if relative.matches('/').count() >= levels {
            continue;
        }
        if !paths {
            items.extend(symbols(index, &file.path, None, kind, None)?);
        } else if kind != Some("directory") {
            items.push(Item::file(&file.path, "file"));
        }
    }
    Ok(items)
}

fn accepts(kind: Option<&str>, actual: Kind) -> bool {
    match kind {
        None => actual != Kind::Impl,
        Some("function") => actual.is_callable(),
        Some("type") => actual.is_type() || actual == Kind::TypeAlias,
        Some(name) => <&str>::from(actual) == name,
    }
}

fn symbols(
    index: &Index,
    path: &str,
    selected: Option<&Declaration>,
    kind: Option<&str>,
    depth: Option<u32>,
) -> Result<Vec<Item>> {
    let all = index.store.declarations().find_in_file(path)?;
    let mut items: Vec<_> = all
        .iter()
        .filter(|d| d.kind != Kind::File && accepts(kind, d.kind))
        .filter(|d| {
            level(d, selected).is_some_and(|level| depth.is_none_or(|max| level <= max as usize))
        })
        .map(|d| Item::declaration(d, d.kind.into()))
        .collect();
    if selected.is_none() && items.is_empty() && matches!(kind, None | Some("file")) {
        items.push(Item::file(path, "file"));
    }
    Ok(items)
}

fn level(d: &Declaration, selected: Option<&Declaration>) -> Option<usize> {
    let nesting = d.qualified.matches('.').count() + 1;
    let Some(root) = selected else { return Some(nesting) };
    // Methods can be in a separate impl, outside the type's line range.
    let member = root.kind.is_type()
        && d.qualified.strip_prefix(&root.qualified).is_some_and(|tail| tail.starts_with('.'));
    if d.id != root.id && !root.holds(d) && !member {
        return None;
    }
    Some(nesting.saturating_sub(root.qualified.matches('.').count() + 1))
}
