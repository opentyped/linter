//! Combine structural, name, text and semantic evidence for the same selection.
use super::rank::{self, inside};
use std::collections::HashSet;

use anyhow::{Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use source::Root;
use store::{Declaration, Directory, File};

use super::Item;
use crate::Index;

pub(super) fn page(
    index: &Index,
    query: &str,
    within: Option<&str>,
    count: usize,
    start: usize,
) -> Result<super::Page> {
    ensure!(
        (1..=100).contains(&count),
        FailureKind::InvalidArgument.message("limit must be 1–100")
    );
    ensure!(start <= 100_000, FailureKind::InvalidArgument.message("narrow the search scope"));
    let (hits, incomplete) = answer(index, query, within, start + count + 1)?;
    let mut page = super::Page::new(hits, start, count, 6000);
    if incomplete {
        page.notice = Some(
            "Literal search skipped large files or reached its scan limit. Use within to narrow the search.",
        );
    }
    Ok(page)
}

fn scope_path(path: &str) -> &str {
    let scope = path.trim_start_matches("./").trim_end_matches('/');
    if scope == "." { "" } else { scope }
}

fn answer(
    index: &Index,
    query: &str,
    within: Option<&str>,
    limit: usize,
) -> Result<(Vec<Item>, bool)> {
    let query = query.trim().trim_start_matches("./");
    ensure!(!query.is_empty(), FailureKind::InvalidArgument.message("provide a search query"));
    let scope = scope_path(within.unwrap_or(""));
    if let Some(item) = exact(index, query, scope)? {
        return Ok((vec![item], false));
    }
    let lower = query.to_lowercase();
    let normalized = rank::normalize(&lower);
    let files = index.store.files().find_under(&Directory::from(scope.to_owned()))?;
    let count = limit.max(64);
    let mut hits = names(index, query, scope, count)?;
    hits.extend(path_matches(&files, &lower));
    let startup = rank::startup(&normalized);
    if startup {
        hits.extend(startup_matches(index, scope, &lower, &normalized, count)?);
    }
    let selector = !startup && rank::selector(query);
    let (lines, incomplete) = if hits.is_empty() && !rank::question(&lower) {
        literal(&index.root, &files, &lower, count)?
    } else {
        (vec![], false)
    };
    let related = if selector { vec![] } else { related(index, &normalized, scope, count)? };
    Ok((rank::merge(&normalized, scope, hits, lines, &related), incomplete))
}

fn related(index: &Index, query: &str, scope: &str, count: usize) -> Result<Vec<Declaration>> {
    // Take the full fusion window when filtering to a subtree.
    index.about(query, if scope.is_empty() { count } else { 2000 })
}

fn startup_matches(
    index: &Index,
    scope: &str,
    lower: &str,
    normalized: &str,
    count: usize,
) -> Result<Vec<(u8, Item)>> {
    let mut hits = programs(index, scope, normalized)?;
    if normalized != lower {
        hits.extend(names(index, normalized, scope, count)?);
    }
    Ok(hits)
}

fn programs(index: &Index, scope: &str, query: &str) -> Result<Vec<(u8, Item)>> {
    let mut entries: Vec<_> = index
        .store
        .declarations()
        .entrypoints()?
        .into_iter()
        .filter(|d| inside(scope, &d.path))
        .collect();
    let names: HashSet<_> =
        query.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect();
    let mentioned =
        |path: &str| path.split('/').any(|part| names.contains(part.to_lowercase().as_str()));
    if entries.iter().any(|d| mentioned(&d.path)) {
        entries.retain(|d| mentioned(&d.path));
    }
    Ok(entries.iter().map(|d| (0, Item::declaration(d, "startup"))).collect())
}

fn exact(index: &Index, query: &str, scope: &str) -> Result<Option<Item>> {
    if !query.contains(['.', ':', '/']) {
        return Ok(None);
    }
    let name = query.replace("::", ".");
    let found = crate::lookup::optional(index.store.declarations().get_named(&name))?;
    Ok(found.filter(|d| inside(scope, &d.path)).as_ref().map(exact_item))
}

fn exact_item(d: &Declaration) -> Item {
    let role = if d.kind == Kind::File { "file" } else { "match" };
    Item::declaration(d, role)
}

fn path_matches(files: &[File], lower: &str) -> Vec<(u8, Item)> {
    let suffix = format!("/{lower}");
    files
        .iter()
        .filter_map(|file| {
            let path = file.path.to_lowercase();
            if !path.contains(lower) {
                return None;
            }
            let rank = if path == lower {
                0
            } else if path.ends_with(&suffix) {
                1
            } else {
                3
            };
            Some((rank, Item::file(&file.path, "file")))
        })
        .collect()
}

/// The store orders exact names first, then by usage. Grow its prefix until we have
/// enough distinct in-scope targets, so a later page cannot displace earlier results.
fn names(index: &Index, query: &str, scope: &str, limit: usize) -> Result<Vec<(u8, Item)>> {
    let declarations = index.store.declarations();
    let mut hits = Vec::new();
    let lower = query.to_lowercase();
    let mut count = limit.max(64) as u32;
    let mut seen = HashSet::new();
    loop {
        let found = declarations.find_by_name(query, count)?;
        let complete = found.len() < count as usize || count == u32::MAX;
        let eligible = found.into_iter().filter(|d| candidate(d, scope));
        for d in eligible {
            if !seen.insert(d.place()) {
                continue;
            }
            let rank = if d.name.to_lowercase() == lower { 1 } else { 2 };
            hits.push((rank, Item::declaration(&d, "match")));
            if seen.len() >= limit {
                break;
            }
        }
        if complete || seen.len() >= limit {
            break;
        }
        count = count.saturating_mul(4);
    }
    hits.extend(spellings(index, &lower, scope)?);
    Ok(hits)
}

fn candidate(d: &Declaration, scope: &str) -> bool {
    d.kind != Kind::File && inside(scope, &d.path)
}

fn spellings(index: &Index, lower: &str, scope: &str) -> Result<Vec<(u8, Item)>> {
    let mut hits = Vec::new();
    // Tool spellings such as workflow_start also name enum variants like WorkflowStart.
    let compact = lower.replace(['_', '-'], "");
    if compact != lower && !compact.is_empty() {
        let found = candidates(index, &compact, scope)?;
        let exact = found.iter().filter(|d| d.name.to_lowercase() == compact);
        hits.extend(exact.map(|d| (1, Item::declaration(d, "match"))));
    }
    hits.extend(qualified(index, &lower.replace("::", "."), scope)?);
    Ok(hits)
}

fn candidates(index: &Index, name: &str, scope: &str) -> Result<Vec<Declaration>> {
    let mut found = index.store.declarations().find_by_name(name, u32::MAX)?;
    found.retain(|d| candidate(d, scope));
    Ok(found)
}

fn qualified(index: &Index, name: &str, scope: &str) -> Result<Vec<(u8, Item)>> {
    let Some((_, leaf)) = name.rsplit_once('.').filter(|(_, leaf)| !leaf.is_empty()) else {
        return Ok(vec![]);
    };
    let tail = format!(".{name}");
    let found = candidates(index, leaf, scope)?;
    let matches = found.iter().filter(|d| {
        let full = d.qualified.to_lowercase();
        full == name || full.ends_with(&tail)
    });
    Ok(matches.map(|d| (0, Item::declaration(d, "match"))).collect())
}

/// Search only indexed text, including files without a parser. Bound cold reads on a miss.
fn literal(root: &Root, files: &[File], query: &str, limit: usize) -> Result<(Vec<Item>, bool)> {
    let mut scan = Scan { remaining: 16 * 1024 * 1024, incomplete: false };
    let mut items = Vec::new();
    for (i, file) in files.iter().enumerate() {
        if items.len() >= limit {
            break;
        }
        if i >= 2048 || scan.remaining == 0 {
            return Ok((items, true));
        }
        if let Some(text) = scan.text(root, &file.path)? {
            items.extend(lines(file, &text, query, limit - items.len()));
        }
    }
    Ok((items, scan.incomplete))
}

struct Scan {
    remaining: u64,
    incomplete: bool,
}

impl Scan {
    fn text(&mut self, root: &Root, path: &str) -> Result<Option<String>> {
        let Some(size) = regular_size(root, path)? else { return Ok(None) };
        if size > self.remaining.min(1024 * 1024) {
            self.incomplete = true;
            return Ok(None);
        }
        self.remaining -= size;
        let bytes = root.read(path)?;
        Ok(String::from_utf8(bytes).ok().filter(|text| !text.contains('\0')))
    }
}

fn regular_size(root: &Root, path: &str) -> Result<Option<u64>> {
    let file = root.directory.join(path);
    let reading = |error| source::read_error(error, path);
    let meta = file.symlink_metadata().map_err(reading)?;
    let regular = meta.is_file() && file.canonicalize().map_err(reading)? == file;
    Ok(regular.then_some(meta.len()))
}

fn lines(file: &File, text: &str, query: &str, limit: usize) -> Vec<Item> {
    if !text.to_lowercase().contains(query) {
        return vec![];
    }
    let matches = (1_u32..)
        .zip(text.lines())
        .filter(|(_, raw)| raw.to_lowercase().contains(query))
        .take(limit);
    matches
        .map(|(line, raw)| Item {
            path: file.path.clone(),
            target: format!("{}:{line}", file.path),
            label: raw.trim().chars().take(160).collect(),
            role: "match".into(),
            source: None,
            line: Some(line),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{File, Root, literal};
    use anyhow::{Context as _, Result};
    use error::{Error as Failure, Kind};

    #[test]
    fn missing_indexed_file_fails_literal_search() -> Result<()> {
        let directory = std::env::current_dir()?;
        let root = Root { here: directory.clone(), directory };
        let file = File { path: "missing-indexed-file.txt".into(), language: None, test: false };
        let error = literal(&root, &[file], "query", 5).err().context("expected a read error")?;
        assert!(error.is::<std::io::Error>());
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::NotFound);
        assert!(failure.message.contains("missing-indexed-file.txt"));
        Ok(())
    }
}
