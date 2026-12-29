//! Combine structural, name, text and semantic evidence for the same selection.
use super::rank::{self, inside};
use std::collections::HashSet;

use anyhow::{Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;

use store::{Declaration, Directory, File};

use super::{Item, text::Reader};
use crate::Index;

const MAX_OFFSET: usize = 100_000;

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
    ensure!(start <= MAX_OFFSET, FailureKind::InvalidArgument.message("narrow the search scope"));
    // Navigation targets stay repository-relative even when launched in a subdirectory.
    let directory = index.root().to_owned();
    let root = source::Root { here: directory.clone(), directory };
    let scope = root.path(within.unwrap_or_default())?;
    let (hits, incomplete) = answer(index, query, &scope, start, start + count + 1)?;
    let mut page = super::Page::new(hits, start, count, 6000);
    if page.next.is_some_and(|offset| offset > MAX_OFFSET) {
        page.next = None;
        page.notice =
            Some("Search reached the last supported offset. Narrow the query or use within.");
    } else if incomplete {
        page.notice = Some(
            "Literal search skipped large files or reached its scan limit. Use within to narrow the search.",
        );
    }
    Ok(page)
}

fn answer(
    index: &Index,
    query: &str,
    scope: &str,
    start: usize,
    limit: usize,
) -> Result<(Vec<Item>, bool)> {
    let query = query.trim().trim_start_matches("./");
    ensure!(!query.is_empty(), FailureKind::InvalidArgument.message("provide a search query"));
    let directory = Directory::from(scope.to_owned());
    if query.contains(['.', ':', '/']) {
        let found = index.store.declarations().find_named(&query.replace("::", "."), &directory)?;
        if !found.is_empty() {
            return Ok((found.iter().map(exact_item).collect(), false));
        }
    }
    let lower = query.to_lowercase();
    let normalized = rank::normalize(&lower);
    let files = index.store.files().find_under(&directory)?;
    let selector = rank::selector(query, &normalized);
    let startup = !selector && rank::startup(&normalized);
    let count = if selector { limit } else { limit.max(rank::PREFIX) };
    let mut hits = names(index, query, scope, count)?;
    hits.extend(path_matches(&files, &lower));
    if startup {
        hits.extend(programs(index, scope, &normalized)?);
        if normalized != lower {
            hits.extend(names(index, &normalized, scope, count)?);
        }
    }
    let rerank = !selector && start < rank::PREFIX && !hits.is_empty();
    let (lines, incomplete) = if hits.is_empty() && !rank::question(&lower) {
        Reader::scan(&index.root.directory).literal(&files, &lower, limit.max(64))?
    } else {
        (vec![], false)
    };
    hits.extend(lines.into_iter().map(|line| (2, line)));
    let related = |window| {
        if selector { Ok(vec![]) } else { index.about(&normalized, window) }
    };
    let ranking = rank::Ranking { query: &normalized, scope, rerank };
    Ok((ranking.merge(hits, limit, related)?, incomplete))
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
        let full = d.qualified().to_lowercase();
        full == name || full.ends_with(&tail)
    });
    Ok(matches.map(|d| (0, Item::declaration(d, "match"))).collect())
}

#[cfg(test)]
mod tests {
    use super::{File, Reader};
    use anyhow::{Context as _, Result};
    use error::{Error as Failure, Kind};

    #[test]
    fn missing_indexed_file_fails_literal_search() -> Result<()> {
        let directory = std::env::current_dir()?;
        let file = File { path: "missing-indexed-file.txt".into(), language: None, test: false };
        let error = Reader::scan(&directory)
            .literal(&[file], "query", 5)
            .err()
            .context("expected a read error")?;
        assert!(error.is::<std::io::Error>());
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::NotFound);
        assert!(failure.message.contains("missing-indexed-file.txt"));
        Ok(())
    }
}
