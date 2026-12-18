use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use store::{Symbol, Symbols, usage};

use crate::{
    found::{Excerpt, Explored, Piece, Place},
    reader::Reader,
};

/// How many letters of code are shown: more at once is not read.
const ROOM: usize = 24_000;

/// How many lines something has that is shown whole, when something in it was found too.
const WHOLE: u32 = 60;

/// `found`, with its code as far as there is room for it, and how it hangs together.
pub(crate) fn explore(reader: Reader, found: &Symbols) -> Result<Explored> {
    // What is in something that is shown whole is shown with it.
    let is_shown = |one: &&Symbol| !found.iter().any(|it| it.holds(one) && is_whole(it, found));
    let mut room = ROOM;
    let mut files: Vec<(&str, BTreeMap<u32, Piece>)> = Vec::new();
    for one in found.iter().filter(is_shown) {
        let piece = piece(reader, one, is_whole(one, found), &mut room)?;
        let at = files.iter().position(|(path, _)| *path == one.path).unwrap_or(files.len());
        if at == files.len() {
            files.push((&one.path, BTreeMap::new()));
        }
        files[at].1.insert(one.id, piece);
    }
    let part = |(path, pieces): (&str, BTreeMap<u32, Piece>)| Excerpt {
        path: path.to_owned(),
        pieces: pieces.into_values().collect(),
    };
    Ok(Explored { files: files.into_iter().map(part).collect(), links: links(reader, found)? })
}

/// Whether all of `one` is shown: what is long is told by what in it was found.
fn is_whole(one: &Symbol, found: &[Symbol]) -> bool {
    one.lines.1 - one.lines.0 < WHOLE || !found.iter().any(|other| one.holds(other))
}

/// `one`, with its code when it is to be `whole` and there is `room` left.
fn piece(reader: Reader, one: &Symbol, whole: bool, room: &mut usize) -> Result<Piece> {
    let code = if whole { Some(reader.code(one)?) } else { None };
    let cut = code.as_ref().is_some_and(|code| code.len() > *room);
    let code = code.filter(|_| !cut);
    *room -= code.as_ref().map_or(0, String::len);
    let users = reader.users(one)?;
    Ok(Piece {
        place: Place::from(one),
        notes: reader.notes(one)?,
        users: users.sure.len(),
        maybe: users.maybe.len(),
        cut,
        code,
    })
}

/// Which of `found` uses which.
fn links(reader: Reader, found: &[Symbol]) -> Result<Vec<String>> {
    let mut links = BTreeSet::new();
    for to in found {
        let used = usage::db::of(&reader.0.store, to)?;
        links.extend(used.iter().filter_map(|used| {
            let is_user = |from: &&Symbol| from.id == used.by.id || from.holds(&used.by);
            let from = found.iter().find(is_user).filter(|from| !from.holds(to))?;
            Some(format!("{} uses {} at {}:{}", from.name, to.name, used.by.path, used.line))
        }));
    }
    Ok(links.into_iter().collect())
}
