use std::collections::BTreeSet;

use anyhow::Result;
use store::{Declaration, Usage};

use super::budget::Budget;
use crate::{
    Index,
    answer::{Code, Excerpt, Exploration, Piece, Place},
    subject::Subject,
};

/// How many lines something has that is given whole, when something in it was found too.
const WHOLE: u32 = 60;

/// `found`, with its code as far as there is room for it, by file, the files by the first found in each and
/// each file in its order; and how it hangs together.
pub(crate) fn answer(index: &Index, found: &[Declaration]) -> Result<Exploration> {
    let mut budget = Budget::EXPLORE;
    let whole: Vec<bool> = found.iter().map(|one| is_whole(one, found)).collect();
    // What is in something given whole is given with it.
    let held =
        |one: &Declaration| found.iter().zip(&whole).any(|(it, whole)| *whole && it.holds(one));
    // The room is taken the most first.
    let mut pieces = Vec::new();
    for (one, whole) in found.iter().zip(&whole).filter(|(one, _)| !held(one)) {
        pieces.push((one, piece(&Subject::new(index, one.clone()), *whole, &mut budget)?));
    }
    // A file comes where the first given of it comes; of two in a file, the one declared first has the lesser id.
    let given: Vec<&str> = pieces.iter().map(|(one, _)| one.path.as_str()).collect();
    let rank = |path: &str| given.iter().position(|it| *it == path);
    pieces.sort_by_key(|(one, _)| (rank(&one.path), one.id));
    let mut files: Vec<Excerpt> = Vec::new();
    for (one, piece) in pieces {
        match files.last_mut().filter(|file| file.path == one.path) {
            Some(file) => file.pieces.push(piece),
            None => files.push(Excerpt { path: one.path.clone(), pieces: vec![piece] }),
        }
    }
    Ok(Exploration { files, links: links(index, found)? })
}

/// Whether all of `one` is given: what is long is told by what in it was found.
fn is_whole(one: &Declaration, found: &[Declaration]) -> bool {
    let (first, last) = one.lines.into();
    last - first < WHOLE || !found.iter().any(|other| one.holds(other))
}

/// `subject`, with its code where it is `whole` and there is room left in `budget`.
fn piece(subject: &Subject, whole: bool, budget: &mut Budget) -> Result<Piece> {
    let code = if whole { budget.take(subject.code()?) } else { Code::Parts };
    let callers = subject.callers()?;
    Ok(Piece {
        place: Place::from(subject.declaration()),
        notes: subject.notes()?,
        users: callers.certain().len(),
        maybe: callers.maybe().len(),
        code,
    })
}

/// Which of `found` uses which, and where.
fn links(index: &Index, found: &[Declaration]) -> Result<Vec<String>> {
    let mut links = BTreeSet::new();
    for to in found {
        let used = index.store.usages().find_of(to)?;
        links.extend(used.iter().filter_map(|used| link(found, to, used)));
    }
    Ok(links.into_iter().collect())
}

/// How `used` of `to` is told: by the first of `found` that is its user or holds it, and does not hold `to`.
fn link(found: &[Declaration], to: &Declaration, used: &Usage) -> Option<String> {
    let is_user = |from: &&Declaration| from.id == used.by.id || from.holds(&used.by);
    let from = found.iter().find(is_user).filter(|from| !from.holds(to))?;
    Some(format!("{} uses {} at {}:{}", from.name, to.name, used.by.path, used.line))
}
