use std::collections::BTreeSet;

use anyhow::Result;
use store::Declaration;

use super::Subject;
use crate::{
    Index,
    answer::{
        self,
        exploration::{Code, Exploration, Piece, Reference},
    },
};

/// Under how many lines something that holds others found is given whole.
const LINES: u32 = 60;

/// How many characters of code an exploration gives at most: more at once is not read.
const ROOM: usize = 24_000;

/// `found`, with its code as far as there is room for it, by file; and how it hangs together.
pub(crate) fn answer(index: &Index, found: &[Declaration]) -> Result<Exploration> {
    let whole: Vec<&Declaration> = found.iter().filter(|one| is_whole(one, found)).collect();
    let mut budget = Budget { left: ROOM };
    let mut pieces = Vec::new();
    // What is in something given whole is given with it; the room is taken the most first.
    for one in found.iter().filter(|one| !whole.iter().any(|it| it.holds(one))) {
        let subject = Subject::new(index, one.clone());
        let code = if whole.contains(&one) { budget.take(subject.code()?) } else { Code::Members };
        pieces.push((one, piece(&subject, code)?));
    }
    Ok(Exploration::new(pieces, references(index, found)?))
}

/// Whether all of `one` is given: what is long is told by what in it was found.
fn is_whole(one: &Declaration, found: &[Declaration]) -> bool {
    let (first, last) = one.span.into();
    last - first + 1 < LINES || !found.iter().any(|other| one.holds(other))
}

/// `subject`, with what is given of its `code`.
fn piece(subject: &Subject, code: Code) -> Result<Piece> {
    let callers = subject.callers()?;
    Ok(Piece {
        declaration: answer::Declaration::from(subject.declaration()),
        notes: subject.notes()?,
        users: callers.certain().len(),
        maybe: callers.maybe().len(),
        code,
    })
}

/// Which of `found` uses which, and where.
fn references(index: &Index, found: &[Declaration]) -> Result<Vec<Reference>> {
    let mut all = BTreeSet::new();
    for to in found {
        let references = index.store.references().find_of(to)?;
        all.extend(references.iter().filter_map(|reference| tell(found, to, reference)));
    }
    Ok(all.into_iter().collect())
}

/// Tells `reference` of `to` by the first of `found` that is its user or holds it, and does not hold `to`.
fn tell(
    found: &[Declaration],
    to: &Declaration,
    reference: &store::Reference,
) -> Option<Reference> {
    let store::Reference { by, line, .. } = reference;
    let is_user = |from: &&Declaration| from.id == by.id || from.holds(by);
    let from = found.iter().find(is_user).filter(|from| !from.holds(to))?;
    Some(Reference {
        user: from.name.clone(),
        used: to.name.clone(),
        at: format!("{}:{line}", by.path),
    })
}

/// The room left for code in an exploration.
struct Budget {
    /// How many characters.
    left: usize,
}

impl Budget {
    /// `text`, where there is room left for it, which it then takes; else that there is none.
    fn take(&mut self, text: String) -> Code {
        match self.left.checked_sub(text.chars().count()) {
            Some(left) => {
                self.left = left;
                Code::Whole(text)
            }
            None => Code::NoRoom,
        }
    }
}
