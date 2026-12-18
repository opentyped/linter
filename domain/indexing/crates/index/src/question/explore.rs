use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use store::{Declaration, Id};

use crate::{
    Index,
    answer::{Code, Excerpt, Exploration, Piece, Place},
    subject::Subject,
};

/// How many letters of code are shown: more at once is not read.
const ROOM: usize = 24_000;

/// How many lines something has that is shown whole, when something in it was found too.
const WHOLE: u32 = 60;

/// `found`, with its code as far as there is room for it, and how it hangs together.
pub(crate) fn answer(index: &Index, found: &[Declaration]) -> Result<Exploration> {
    // What is in something that is shown whole is shown with it.
    let is_shown =
        |one: &&Declaration| !found.iter().any(|it| it.holds(one) && is_whole(it, found));
    let mut room = ROOM;
    let mut files: Vec<(&str, BTreeMap<Id, Piece>)> = Vec::new();
    for one in found.iter().filter(is_shown) {
        let piece = piece(index, one, is_whole(one, found), &mut room)?;
        let at = files.iter().position(|(path, _)| *path == one.path).unwrap_or(files.len());
        if at == files.len() {
            files.push((&one.path, BTreeMap::new()));
        }
        files[at].1.insert(one.id, piece);
    }
    let part = |(path, pieces): (&str, BTreeMap<Id, Piece>)| Excerpt {
        path: path.to_owned(),
        pieces: pieces.into_values().collect(),
    };
    Ok(Exploration { files: files.into_iter().map(part).collect(), links: links(index, found)? })
}

/// Whether all of `one` is shown: what is long is told by what in it was found.
fn is_whole(one: &Declaration, found: &[Declaration]) -> bool {
    let (first, last) = one.lines.into();
    last - first < WHOLE || !found.iter().any(|other| one.holds(other))
}

/// `one`, with its code when it is to be `whole` and there is `room` left.
fn piece(index: &Index, one: &Declaration, whole: bool, room: &mut usize) -> Result<Piece> {
    let subject = Subject::new(index, one.clone());
    let code = match whole.then(|| subject.code()).transpose()? {
        None => Code::Parts,
        Some(text) if text.len() > *room => Code::NoRoom,
        Some(text) => {
            *room -= text.len();
            Code::Whole(text)
        }
    };
    let users = subject.callers()?;
    Ok(Piece {
        place: Place::from(one),
        notes: subject.notes()?,
        users: users.certain().len(),
        maybe: users.maybe().len(),
        code,
    })
}

/// Which of `found` uses which.
fn links(index: &Index, found: &[Declaration]) -> Result<Vec<String>> {
    let mut links = BTreeSet::new();
    for to in found {
        let used = index.store.usages().find_of(to)?;
        links.extend(used.iter().filter_map(|used| {
            let is_user = |from: &&Declaration| from.id == used.by.id || from.holds(&used.by);
            let from = found.iter().find(is_user).filter(|from| !from.holds(to))?;
            Some(format!("{} uses {} at {}:{}", from.name, to.name, used.by.path, used.line))
        }));
    }
    Ok(links.into_iter().collect())
}
