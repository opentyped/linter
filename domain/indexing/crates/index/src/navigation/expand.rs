//! Selected source and nearby signatures. Only outgoing, resolved edges expand into source.
use std::{
    collections::{BTreeSet, VecDeque},
    path::Path,
};

use anyhow::{Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use position::{Line, Lines};
use store::{Declaration, Directory, reference::Target};

use super::{
    Item, page,
    text::{INVALID_LINE, Reader},
};
use crate::{Index, annotations::Annotations};

/// Limits on work before pagination, shared across all selected roots.
const VISITS: usize = 128;

pub(super) fn answer(index: &Index, targets: &[String], depth: u32) -> Result<(Vec<Item>, bool)> {
    let mut reader = Reader::new(index.root());
    let Selection { roots, mut items } = selections(index, targets, &mut reader, true)?;
    annotate(index.root(), &mut items)?;
    let limited = dependencies(index, &roots, depth, &mut items, &mut reader)?;
    for one in &roots {
        for usage in index.store.references().find_of(one)? {
            items.push(Item::declaration(&usage.by, "consumer"));
        }
    }
    siblings(index, &roots, &mut items)?;
    possible(index, &roots, &mut items)?;
    Ok((unique(items), limited))
}

/// Attach notes to resolved roots before adding dependencies and surrounding signatures.
pub(super) fn annotate(root: &Path, items: &mut [Item]) -> Result<()> {
    let notes = Annotations::load(root, items.iter().map(|item| item.path.as_str()))?;
    for item in items {
        if let (Some(first), Some(last)) = (item.line, item.end_line) {
            let lines = Lines { first: first.into(), last: last.into() };
            item.annotations = page::annotations(notes.matching(&item.path, Some(lines)));
        }
    }
    Ok(())
}

/// Literal text can have a location without a declaration in the graph.
pub(super) struct Selection {
    pub(super) items: Vec<Item>,
    pub(super) roots: Vec<Declaration>,
}

pub(super) fn resolve(index: &Index, targets: &[String]) -> Result<Selection> {
    let mut reader = Reader::new(index.root());
    selections(index, targets, &mut reader, false)
}

fn selections(
    index: &Index,
    targets: &[String],
    reader: &mut Reader<'_>,
    with_source: bool,
) -> Result<Selection> {
    let mut seen = BTreeSet::new();
    let mut selection = Selection { items: Vec::new(), roots: Vec::new() };
    for target in targets {
        let name = target.trim().trim_start_matches("./").replace("::", ".");
        let (mut item, one) = locate(index, &name)?;
        if !seen.insert(item.target.clone()) {
            continue;
        }
        if with_source || (one.is_none() && item.line.is_some()) {
            reader.select(&mut item, one.as_ref())?;
        }
        selection.items.push(item);
        selection.roots.extend(one);
    }
    Ok(selection)
}

fn locate(index: &Index, name: &str) -> Result<(Item, Option<Declaration>)> {
    let line = name.rsplit_once(':').and_then(|(path, n)| Some((path, n.parse::<u32>().ok()?)));
    // Only a line without a declaration start may fall back to the enclosing body or file.
    let one = match line {
        Some((path, n)) => {
            match crate::lookup::optional(index.store.declarations().get_named(name))? {
                Some(one) => Some(one),
                None => containing(index, path, n)?,
            }
        }
        None => named(index, name)?,
    };
    let item = selection_item(name, one.as_ref(), line);
    Ok((item, one))
}

fn named(index: &Index, name: &str) -> Result<Option<Declaration>> {
    match index.store.declarations().get_named(name) {
        Ok(one) => Ok(Some(one)),
        Err(error) if crate::lookup::missing(&error) && indexed(index, name)? => Ok(None),
        Err(error) => Err(error),
    }
}

fn selection_item(name: &str, one: Option<&Declaration>, line: Option<(&str, u32)>) -> Item {
    let mut item =
        one.map_or_else(|| Item::file(name, "selected"), |d| Item::declaration(d, "selected"));
    // Keep a literal hit's requested line until its source range has been checked.
    if let Some((path, n)) = line {
        if one.is_none() {
            path.clone_into(&mut item.path);
        }
        item.line = Some(n);
    }
    item
}

fn indexed(index: &Index, path: &str) -> Result<bool> {
    let files = index.store.files().find_under(&Directory::from(path.to_owned()))?;
    Ok(files.iter().any(|file| file.path == path))
}

/// Search can return a literal inside a body or between declarations.
fn containing(index: &Index, path: &str, n: u32) -> Result<Option<Declaration>> {
    ensure!(n > 0, FailureKind::InvalidArgument.message(INVALID_LINE));
    let all = index.store.declarations().find_in_file(path)?;
    ensure!(
        !all.is_empty() || indexed(index, path)?,
        FailureKind::NotFound.message(format!("unknown indexed file `{path}`"))
    );
    let line = Line::from(n);
    Ok(all
        .into_iter()
        .filter(|d| !matches!(d.kind, Kind::File | Kind::Impl) && d.lines.holds(line))
        .min_by_key(|d| (d.body.first != line, d.body.count())))
}

/// The first visit is the shortest path from any selection. The boundary gets signatures only.
fn dependencies(
    index: &Index,
    roots: &[Declaration],
    depth: u32,
    items: &mut Vec<Item>,
    reader: &mut Reader<'_>,
) -> Result<bool> {
    let mut limited = false;
    let mut seen: BTreeSet<_> = roots.iter().map(|one| one.id).collect();
    let mut queue: VecDeque<_> = roots.iter().cloned().map(|one| (one, depth)).collect();
    while let Some((one, levels)) = queue.pop_front() {
        let uses = index.store.references().find_by(&one)?;
        let children = uses.into_iter().filter_map(|usage| match usage.target {
            Target::Declaration(d) if d.kind != Kind::Impl => Some(d),
            _ => None,
        });
        for next in children {
            if !seen.insert(next.id) {
                continue;
            }
            let mut item = Item::declaration(&next, "dependency");
            if levels > 0 && seen.len() <= VISITS {
                reader.attach(&mut item, Some(&next))?;
                limited |= item.source.is_none();
                queue.push_back((next, levels - 1));
            }
            limited |= levels > 0 && seen.len() > VISITS;
            items.push(item);
        }
    }
    Ok(limited)
}

/// Name-only matches are context, never edges to follow.
pub(super) fn possible(index: &Index, roots: &[Declaration], items: &mut Vec<Item>) -> Result<()> {
    for one in roots {
        for mention in index.store.mentions().find_of(one)? {
            items.push(Item::declaration(&mention.by, "possible"));
        }
    }
    Ok(())
}

fn siblings(index: &Index, roots: &[Declaration], items: &mut Vec<Item>) -> Result<()> {
    let is_sibling = |other: &Declaration| {
        other.kind != Kind::Impl && !roots.iter().any(|d| d.holds(other) || other.holds(d))
    };
    let mut files = BTreeSet::new();
    for one in roots {
        if !files.insert(&one.path)
            || roots.iter().any(|d| d.path == one.path && d.kind == Kind::File)
        {
            continue;
        }
        let outline = index.store.declarations().find_outline(&one.path)?;
        items.extend(
            outline.into_iter().filter(is_sibling).map(|d| Item::declaration(&d, "sibling")),
        );
    }
    Ok(())
}

/// Emit stronger evidence first, so a mention cannot replace a known use or selected source.
pub(super) fn unique(mut items: Vec<Item>) -> Vec<Item> {
    let mut seen = BTreeSet::new();
    items.retain(|item| seen.insert(item.target.clone()));
    items
}
