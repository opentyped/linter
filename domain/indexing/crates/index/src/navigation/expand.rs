//! Selected source and nearby signatures. Only outgoing, resolved edges expand into source.
use std::{
    collections::{BTreeSet, VecDeque},
    fs::File,
    io::Read as _,
};

use anyhow::{Context as _, Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use position::Line;
use store::{Declaration, Directory, reference::Target};

use super::Item;
use crate::Index;

/// Limits on work before pagination, shared across all selected roots.
const VISITS: usize = 128;
const FILE_BYTES: u64 = 2 * 1024 * 1024;
const READ_BYTES: u64 = 16 * 1024 * 1024;

pub(super) fn answer(index: &Index, targets: &[String], depth: u32) -> Result<(Vec<Item>, bool)> {
    let mut remaining = READ_BYTES;
    let Selection { roots, mut items } = selections(index, targets, &mut remaining, true)?;
    let limited = dependencies(index, &roots, depth, &mut items, &mut remaining)?;
    for one in &roots {
        for usage in index.store.references().find_of(one)? {
            items.push(Item::declaration(&usage.by, "consumer"));
        }
    }
    siblings(index, &roots, &mut items)?;
    possible(index, &roots, &mut items)?;
    Ok((unique(items), limited))
}

/// Literal text can have a location without a declaration in the graph.
pub(super) struct Selection {
    pub(super) items: Vec<Item>,
    pub(super) roots: Vec<Declaration>,
}

pub(super) fn resolve(index: &Index, targets: &[String]) -> Result<Selection> {
    let mut remaining = READ_BYTES;
    selections(index, targets, &mut remaining, false)
}

fn selections(
    index: &Index,
    targets: &[String],
    remaining: &mut u64,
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
            selected_source(index, &mut item, one.as_ref(), remaining)?;
        }
        selection.items.push(item);
        selection.roots.extend(one);
    }
    Ok(selection)
}

fn locate(index: &Index, name: &str) -> Result<(Item, Option<Declaration>)> {
    let line = name.rsplit_once(':').and_then(|(path, n)| Some((path, n.parse::<u32>().ok()?)));
    let one = match line {
        Some((path, n)) => containing(index, path, n)?,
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
    ensure!(n > 0, FailureKind::InvalidArgument.message("line numbers start at 1"));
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

fn selected_source(
    index: &Index,
    item: &mut Item,
    one: Option<&Declaration>,
    remaining: &mut u64,
) -> Result<()> {
    source(index, item, one, remaining)?;
    let text = item.source.as_deref().with_context(|| {
        FailureKind::FailedPrecondition.message(format!(
            "cannot expand {}: expected a regular UTF-8 text file within the read limits",
            item.target
        ))
    })?;
    ensure!(
        !text.trim().is_empty(),
        FailureKind::NotFound.message(format!("no source at {}", item.target))
    );
    Ok(())
}

fn source(
    index: &Index,
    item: &mut Item,
    one: Option<&Declaration>,
    remaining: &mut u64,
) -> Result<()> {
    let Some(text) = read(index, &item.path, remaining)
        .map_err(|error| source::read_error(error, &item.path))?
    else {
        return Ok(());
    };
    let (first, last) = match (one, item.line) {
        (Some(d), _) if d.kind != Kind::File => {
            (u32::from(d.lines.first).max(1), u32::from(d.lines.last))
        }
        (None, Some(n)) => (n.saturating_sub(8).max(1), n.saturating_add(8)),
        _ => {
            item.source = Some(text);
            item.line = Some(1);
            return Ok(());
        }
    };
    let lines =
        text.lines().skip((first - 1) as usize).take(last.saturating_sub(first - 1) as usize);
    let snippet = lines.collect::<Vec<_>>();
    if let Some(n) = item.line {
        ensure!(
            n >= first && ((n - first) as usize) < snippet.len(),
            FailureKind::NotFound.message(format!("no such line: {}:{n}", item.path))
        );
    }
    item.source = Some(snippet.join("\n"));
    item.line = Some(first);
    Ok(())
}

/// Never follow a symlink out of the indexed tree or load a growing file without a bound.
fn read(index: &Index, path: &str, remaining: &mut u64) -> std::io::Result<Option<String>> {
    let file = index.root().join(path);
    if !file.starts_with(index.root()) {
        return Ok(None);
    }
    let meta = file.symlink_metadata()?;
    let limit = FILE_BYTES.min(*remaining);
    if !meta.is_file() || meta.len() > limit || file.canonicalize()? != file {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    File::open(file)?.take(limit + 1).read_to_end(&mut bytes)?;
    *remaining = remaining.saturating_sub(bytes.len() as u64);
    if bytes.len() as u64 > limit || bytes.contains(&0) {
        return Ok(None);
    }
    Ok(String::from_utf8(bytes).ok())
}

/// The first visit is the shortest path from any selection. The boundary gets signatures only.
fn dependencies(
    index: &Index,
    roots: &[Declaration],
    depth: u32,
    items: &mut Vec<Item>,
    remaining: &mut u64,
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
                source(index, &mut item, Some(&next), remaining)?;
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
