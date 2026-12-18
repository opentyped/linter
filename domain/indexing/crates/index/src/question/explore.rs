use std::collections::BTreeSet;

use anyhow::Result;
use store::{Declaration, Usage};

use super::budget::Budget;
use crate::{
    Index,
    answer::{Code, Excerpt, Exploration, Link, Piece, Place},
    subject::Subject,
};

/// Up to how many lines apart its first and last are, something that holds others found is given whole.
const LINES: u32 = 60;

/// `found`, with its code as far as there is room for it, by file, the files by the first found in each and
/// each file in its order; and how it hangs together.
pub(crate) fn answer(index: &Index, found: &[Declaration]) -> Result<Exploration> {
    let mut budget = Budget::EXPLORE;
    let sized: Vec<(&Declaration, bool)> =
        found.iter().map(|one| (one, is_whole(one, found))).collect();
    // What is in something given whole is given with it.
    let held = |one: &Declaration| sized.iter().any(|(it, whole)| *whole && it.holds(one));
    // The room is taken the most first.
    let mut pieces = Vec::new();
    for &(one, whole) in sized.iter().filter(|(one, _)| !held(one)) {
        let subject = Subject::new(index, one.clone());
        let code = if whole { budget.take(subject.code()?) } else { Code::Parts };
        pieces.push((one, piece(&subject, code)?));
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
    last - first < LINES || !found.iter().any(|other| one.holds(other))
}

/// `subject`, with what is given of its `code`.
fn piece(subject: &Subject, code: Code) -> Result<Piece> {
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
fn links(index: &Index, found: &[Declaration]) -> Result<Vec<Link>> {
    let mut links = BTreeSet::new();
    for to in found {
        let usages = index.store.usages().find_of(to)?;
        links.extend(usages.iter().filter_map(|usage| link(found, to, usage)));
    }
    Ok(links.into_iter().collect())
}

/// How `usage` of `to` is told: by the first of `found` that is its user or holds it, and does not hold `to`.
fn link(found: &[Declaration], to: &Declaration, usage: &Usage) -> Option<Link> {
    let Usage { by, line, .. } = usage;
    let is_user = |from: &&Declaration| from.id == by.id || from.holds(by);
    let from = found.iter().find(is_user).filter(|from| !from.holds(to))?;
    Some(Link { user: from.name.clone(), used: to.name.clone(), at: format!("{}:{line}", by.path) })
}
