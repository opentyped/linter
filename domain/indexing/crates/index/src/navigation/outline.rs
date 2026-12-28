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
    let query = OutlineQuery { index, kind, depth };
    let mut items = Vec::new();
    for target in targets {
        items.extend(query.resolve(target)?);
    }
    let mut unique = HashSet::new();
    items.retain(|item| unique.insert((item.target.clone(), item.label.clone())));
    Ok(items)
}

struct OutlineQuery<'a> {
    index: &'a Index,
    kind: Option<&'a str>,
    depth: Option<u32>,
}

impl OutlineQuery<'_> {
    fn resolve(&self, target: &str) -> Result<Vec<Item>> {
        let path = target.trim().trim_start_matches("./").trim_end_matches('/');
        let path = if path == "." { "" } else { path };
        let files = self.index.store.files().find_under(&Directory::from(path.to_owned()))?;
        if files.is_empty() && !path.is_empty() {
            let selected = self.index.store.declarations().get_named(&path.replace("::", "."))?;
            self.symbols(&selected.path, Some(&selected))
        } else if files.first().is_some_and(|f| f.path == path) {
            self.symbols(path, None)
        } else {
            self.directory(path, &files)
        }
    }

    fn directory(&self, path: &str, files: &[File]) -> Result<Vec<Item>> {
        let Self { kind, depth, .. } = *self;
        // A directory's depth limits the path, not nesting inside the matching files.
        let contents = Self { depth: None, ..*self };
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
                items.extend(contents.symbols(&file.path, None)?);
            } else if kind != Some("directory") {
                items.push(Item::file(&file.path, "file"));
            }
        }
        Ok(items)
    }

    fn accepts(&self, actual: Kind) -> bool {
        match self.kind {
            None => actual != Kind::Impl,
            Some("function") => actual.is_callable(),
            Some("type") => actual.is_type() || actual == Kind::TypeAlias,
            Some(name) => <&str>::from(actual) == name,
        }
    }

    fn symbols(&self, path: &str, selected: Option<&Declaration>) -> Result<Vec<Item>> {
        let all = self.index.store.declarations().find_in_file(path)?;
        let mut items: Vec<_> = levels(&all, selected)
            .filter(|(d, _)| self.accepts(d.kind))
            .filter(|(_, level)| self.depth.is_none_or(|max| *level <= max as usize))
            .map(|(d, _)| Item::declaration(d, d.kind.into()))
            .collect();
        if selected.is_none() && items.is_empty() && matches!(self.kind, None | Some("file")) {
            items.push(Item::file(path, "file"));
        }
        Ok(items)
    }
}

/// Walk in syntax order before applying filters. A separately owned method starts
/// a new branch, and its children belong to that branch at every depth.
fn levels<'a>(
    all: &'a [Declaration],
    selected: Option<&'a Declaration>,
) -> impl Iterator<Item = (&'a Declaration, usize)> {
    let mut parents: Vec<(&Declaration, usize)> = Vec::new();
    let symbols = all.iter().filter(|d| d.kind != Kind::File);
    symbols.filter_map(move |d| {
        while parents.last().is_some_and(|(parent, _)| !parent.holds(d)) {
            parents.pop();
        }
        let depth = level(d, selected, parents.last().map(|(_, n)| *n))?;
        parents.push((d, depth));
        Some((d, depth))
    })
}

fn level(d: &Declaration, selected: Option<&Declaration>, parent: Option<usize>) -> Option<usize> {
    match selected {
        Some(root) if root.id == d.id => Some(0),
        Some(root) if root.owns(d) => Some(1),
        _ if let Some(depth) = parent => Some(depth + 1),
        // A top-level receiver method has an implicit enclosing type.
        None => Some(1 + usize::from(d.qualified() != d.name)),
        Some(_) => None,
    }
}
