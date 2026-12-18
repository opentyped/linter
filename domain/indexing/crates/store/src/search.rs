//! Finding what a question is about.

use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use graph::Kind;

use crate::{
    Store, Symbol, Symbols,
    models::{meaning, symbol, word},
};

/// How little the first places of a ranking differ: <https://dl.acm.org/doi/10.1145/1571941.1572114>.
const EVEN: f64 = 20.0;

/// How far down a ranking it is looked: what is after that says next to nothing.
const DEEP: u32 = 1000;

/// What in `store` is about `question`, the most first, by its words, and by what it means when that is
/// given as a `vector`. What is found counts for where it is in each ranking, and for where its file first
/// is: two that are found in one file speak for both.
///
/// # Errors
///
/// When the store cannot be read.
pub fn about(store: &Store, question: &str, vector: Option<&[f32]>, max: usize) -> Result<Symbols> {
    let mut rankings = vec![word::db::about(store, question, DEEP)?];
    rankings.extend(vector.map(|vector| meaning::db::near(store, vector, DEEP)).transpose()?);
    let (mut symbols, mut files) = (BTreeMap::new(), BTreeMap::new());
    for ranking in &rankings {
        let (mut seen, mut first) = (HashSet::new(), 0.0);
        for (place, (symbol, file)) in (0_u32..).zip(ranking) {
            *symbols.entry((*symbol, *file)).or_insert(0.0) += 1.0 / (EVEN + f64::from(place));
            if seen.insert(*file) {
                *files.entry(*file).or_insert(0.0) += 1.0 / (EVEN + first);
                first += 1.0;
            }
        }
    }
    let whole =
        |((symbol, file), own): ((u32, u32), f64)| (symbol, own + files.get(&file).unwrap_or(&0.0));
    let mut all: Vec<(u32, f64)> = symbols.into_iter().map(whole).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let found = all.into_iter().map(|(id, _)| symbol::db::with(store, id));
    // A file or an `impl` is shown by what is in it.
    let whole = [Kind::File, Kind::Impl].map(<&str>::from);
    let is = |one: &Result<Symbol>| !one.as_ref().is_ok_and(|it| whole.contains(&it.kind.as_str()));
    found.filter(is).take(max).collect::<Result<_>>().map(Symbols)
}
