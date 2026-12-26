//! Preserve exact selections, then combine structural, textual and semantic evidence.
use super::Item;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use store::Declaration;

pub(super) fn inside(scope: &str, path: &str) -> bool {
    scope.is_empty() || Path::new(path).starts_with(scope)
}

/// A qualified name, path or explicit identifier is a lookup, not a question.
pub(super) fn selector(query: &str) -> bool {
    !query.contains(char::is_whitespace)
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

/// Scores are costs. Preserve the index's relevance order within each evidence class.
pub(super) fn merge(
    query: &str,
    scope: &str,
    direct: Vec<(u8, Item)>,
    literal: Vec<Item>,
    related: &[Declaration],
) -> Vec<Item> {
    let precise = direct.iter().any(|(tier, _)| *tier <= 1);
    let positions: HashMap<_, _> =
        related.iter().enumerate().map(|(i, d)| (d.place(), i)).collect();
    let mut candidates = Vec::new();
    for (tier, item) in direct {
        if precise && tier > 1 {
            continue;
        }
        let position = tie_break(&positions, &item, tier, precise);
        candidates.push(((tier, position), item));
    }
    for item in literal {
        candidates.push(((2, 0), item));
    }
    candidates.extend(approximate(query, scope, related, precise));
    candidates.sort_by_key(|(key, _)| *key);
    let mut seen = HashSet::new();
    candidates.into_iter().map(|(_, item)| item).filter(|i| seen.insert(i.target.clone())).collect()
}

// Match counts already order exact names by usage. Break other ties by hybrid rank.
fn tie_break(positions: &HashMap<String, usize>, item: &Item, tier: u8, precise: bool) -> usize {
    if precise && tier == 1 {
        return usize::MAX;
    }
    positions.get(&item.target).copied().unwrap_or(usize::MAX)
}

// When a symbol matches exactly, only add related implementations whose file has
// the same name. Avoid filling the result with weak semantic neighbors.
fn approximate(
    query: &str,
    scope: &str,
    related: &[Declaration],
    precise: bool,
) -> Vec<((u8, usize), Item)> {
    let terms: Vec<_> = query.split_whitespace().filter(|w| w.len() > 2).collect();
    related
        .iter()
        .filter(|d| inside(scope, &d.path))
        .filter(|d| {
            !precise
                || Path::new(&d.path).file_stem().is_some_and(|s| s.eq_ignore_ascii_case(query))
        })
        .enumerate()
        .map(|(i, d)| ((3, cost(d, i, &terms)), Item::declaration(d, "match")))
        .collect()
}

// Prefer signatures that cover multiple query terms. Give a small boost to a
// matching operation in the name without losing the index's text and vector rank.
fn cost(d: &Declaration, i: usize, terms: &[&str]) -> usize {
    let name = d.name.to_lowercase();
    let signature = d.signature.to_lowercase();
    let contains =
        |text: &str| terms.iter().filter(|w| text.contains(w.trim_end_matches('s'))).count();
    let operation = usize::from(contains(&name) > 0);
    let coverage = contains(&signature).min(2);
    i + 2 * (1 - operation) + 3 * (2 - coverage)
}

pub(super) fn question(query: &str) -> bool {
    let Some((first, _)) = query.split_once(' ') else { return false };
    matches!(first, "why" | "what" | "where" | "how" | "which" | "when" | "who")
}
