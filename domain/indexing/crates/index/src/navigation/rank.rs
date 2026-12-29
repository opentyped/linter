//! Preserve exact selections, then combine structural, textual and semantic evidence.
use super::Item;
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use store::Declaration;

pub(super) fn inside(scope: &str, path: &str) -> bool {
    scope.is_empty() || Path::new(path).starts_with(scope)
}

/// A qualified name, path or explicit identifier is a lookup, not a question.
pub(super) fn selector(query: &str, normalized: &str) -> bool {
    !matches!(normalized, "main" | "startup")
        && normalized != ENTRY.concat()
        && !query.contains(char::is_whitespace)
        && (query.contains(['_', '/', ':', '.', '*', '-'])
            || query.chars().skip(1).any(char::is_uppercase))
}

const ENTRY: [&str; 2] = ["entry", "point"];

pub(super) fn normalize(lower: &str) -> String {
    let compound = ENTRY.concat();
    let mut normalized = lower.to_owned();
    for separator in [" ", "-", "_"] {
        normalized = normalized.replace(&ENTRY.join(separator), &compound);
    }
    normalized.replace(&format!("{compound}s"), &compound)
}

pub(super) fn startup(query: &str) -> bool {
    let has = |word: &str| query.split(|c: char| !c.is_alphanumeric()).any(|w| w == word);
    query == "main"
        || has(&ENTRY.concat())
        || has("startup")
        || ((has("start") || has("starts"))
            && ["application", "program", "app", "server"].iter().any(|s| has(s)))
}

/// Rerank at most one maximum-sized page, independent of the requested offset and limit.
pub(super) const PREFIX: usize = 100;

pub(super) struct Ranking<'a> {
    pub(super) query: &'a str,
    pub(super) scope: &'a str,
    pub(super) rerank: bool,
}

impl Ranking<'_> {
    pub(super) fn merge(
        &self,
        mut direct: Vec<(u8, Item)>,
        limit: usize,
        related: impl FnOnce(usize) -> Result<Vec<Declaration>>,
    ) -> Result<Vec<Item>> {
        let precise = direct.iter().any(|(tier, _)| *tier <= 1);
        direct.sort_by_key(|(tier, _)| *tier);
        let mut seen = HashSet::new();
        direct.retain(|(tier, item)| (!precise || *tier <= 1) && seen.insert(item.target.clone()));
        let paths = direct.split_off(direct.partition_point(|(tier, _)| *tier < 3));
        let mut items: Vec<_> = direct.into_iter().map(|(_, item)| item).collect();
        let reorder = self.rerank && !precise && items.len() > 1;
        if !reorder && items.len() >= limit {
            return Ok(items);
        }

        // Filtering can discard a whole prefix of the store's two 1,000-hit rankings.
        let window = (limit + MAX_PENALTY).max(PREFIX);
        let found = related(if precise || !self.scope.is_empty() { 2000 } else { window })?;
        let eligible: Vec<_> =
            found.iter().filter(|d| self.eligible(d, precise)).take(window).collect();
        if reorder {
            promote(&mut items, &eligible);
        }
        if items.len() >= limit {
            return Ok(items);
        }

        // Alternate path fragments and related declarations until either runs out.
        let mut paths = paths.into_iter().map(|(_, item)| item);
        let mut matches = ranked(self.query, eligible, &mut seen);
        for slot in 0..limit - items.len() {
            let next = if slot.is_multiple_of(2) {
                paths.next().or_else(|| matches.next())
            } else {
                matches.next().or_else(|| paths.next())
            };
            let Some(item) = next else { break };
            items.push(item);
        }
        Ok(items)
    }

    fn eligible(&self, d: &Declaration, precise: bool) -> bool {
        inside(self.scope, &d.path)
            && (!precise
                || Path::new(&d.path)
                    .file_stem()
                    .is_some_and(|s| s.eq_ignore_ascii_case(self.query)))
    }
}

// Both prefixes must be fixed. A later name or a newly scored name must never
// displace an item already returned on a shorter page.
fn promote(items: &mut [Item], eligible: &[&Declaration]) {
    let positions: HashMap<_, _> =
        eligible.iter().take(PREFIX).enumerate().map(|(i, d)| (d.place(), i)).collect();
    let count = items.len().min(PREFIX);
    items[..count].sort_by_key(|item| positions.get(&item.target).copied().unwrap_or(usize::MAX));
}

fn ranked(
    query: &str,
    eligible: Vec<&Declaration>,
    seen: &mut HashSet<String>,
) -> impl Iterator<Item = Item> {
    let terms: Vec<_> = query.split_whitespace().filter(|w| w.len() > 2).collect();
    let mut ranked: Vec<_> =
        eligible.into_iter().enumerate().map(|(i, d)| (cost(d, i, &terms), d)).collect();
    ranked.sort_by_key(|(score, _)| *score);
    ranked
        .into_iter()
        .filter(move |(_, d)| seen.insert(d.place()))
        .map(|(_, d)| Item::declaration(d, "match"))
}

const MAX_PENALTY: usize = 2 + 3 * 2;

// Prefer signatures that cover multiple query terms. Give a small boost to a
// matching operation in the name without losing the index's text and vector rank.
fn cost(d: &Declaration, i: usize, terms: &[&str]) -> usize {
    let name = d.name.to_lowercase();
    let signature = d.signature.to_lowercase();
    let contains =
        |text: &str| terms.iter().filter(|w| text.contains(w.trim_end_matches('s'))).count();
    let operation = usize::from(contains(&name) > 0);
    let coverage = contains(&signature).min(2);
    i + MAX_PENALTY - 2 * operation - 3 * coverage
}

pub(super) fn question(query: &str) -> bool {
    let Some((first, _)) = query.split_once(' ') else { return false };
    matches!(first, "why" | "what" | "where" | "how" | "which" | "when" | "who")
}
