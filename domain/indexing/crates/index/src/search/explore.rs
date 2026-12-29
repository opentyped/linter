//! Group ranked declarations by file, limiting source text and showing links between matches.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display, Formatter},
};

use serde::{Serialize, Serializer, ser::SerializeMap as _};
use store::declaration;

use super::{Declaration, Subject};
use crate::{Index, annotations::Annotations};
use anyhow::Result;
use store::Declaration as Indexed;

/// What a question is about, with its code, by file, and how that hangs together.
#[derive(Debug, Serialize)]
pub struct Exploration {
    /// By file, the most first.
    files: Vec<File>,
    /// Which of what is shown uses which: `pay uses save at bank.py:8`.
    #[serde(rename = "links")]
    references: Vec<Reference>,
}

impl Exploration {
    /// `pieces`, each of the declaration it is paired with, by file: the files in the order of the first piece of
    /// each, and each file's pieces as declared; and `references`.
    fn new(pieces: Vec<(&store::Declaration, Piece)>, references: Vec<Reference>) -> Self {
        let mut files: Vec<(&str, BTreeMap<declaration::Id, Piece>)> = Vec::new();
        for (one, piece) in pieces {
            if let Some((_, pieces)) = files.iter_mut().find(|(path, _)| *path == one.path) {
                pieces.insert(one.id, piece);
            } else {
                files.push((&one.path, BTreeMap::from([(one.id, piece)])));
            }
        }
        let file = |(path, pieces): (&str, BTreeMap<_, _>)| File {
            path: path.to_owned(),
            pieces: pieces.into_values().collect(),
        };
        Self { files: files.into_iter().map(file).collect(), references }
    }
}

impl Display for Exploration {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.files.iter().try_for_each(|file| writeln!(f, "{file}"))?;
        if !self.references.is_empty() {
            writeln!(f, "## how it hangs together")?;
        }
        self.references.iter().try_for_each(|reference| writeln!(f, "{reference}"))
    }
}

/// What is explored of one file.
#[derive(Debug, Serialize)]
struct File {
    /// Its path.
    path: String,
    /// What in it, in its order.
    pieces: Vec<Piece>,
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "## {}", self.path)?;
        self.pieces.iter().try_for_each(|piece| piece.fmt(f))
    }
}

/// One thing that is explored.
#[derive(Debug, Serialize)]
struct Piece {
    /// What it is.
    #[serde(flatten)]
    declaration: Declaration,
    /// Current annotations on the selected lines.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    annotations: Vec<String>,
    /// How many are known to use it.
    users: usize,
    /// How many more may, by its name alone.
    maybe: usize,
    /// What is given of its code.
    #[serde(flatten)]
    code: Code,
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { declaration, users, maybe, .. } = self;
        let maybe = if *maybe > 0 { format!(", maybe {maybe} more") } else { String::new() };
        writeln!(f, "{declaration}  (used in {users} places{maybe})")?;
        super::output::annotations(f, &self.annotations)?;
        self.code.fmt(f)
    }
}

/// What is given of the code of something that is explored.
#[derive(Debug)]
enum Code {
    /// All of it, each line with its number.
    Whole(String),
    /// None: it is told by its members that were found, each with its own.
    Members,
    /// None: there was no room left for it.
    NoRoom,
}

impl Serialize for Code {
    /// `code` with the text of what is whole, `cut` where there was no room, and nothing else.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Whole(text) => map.serialize_entry("code", text)?,
            Self::Members => {}
            Self::NoRoom => map.serialize_entry("cut", &true)?,
        }
        map.end()
    }
}

impl Display for Code {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Whole(text) => f.write_str(text),
            Self::Members => Ok(()),
            Self::NoRoom => writeln!(f, "there is no room for its code: `show` it"),
        }
    }
}

/// A use of one explored thing by another: `pay uses save at bank.py:8`. References are in the order of their
/// text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Reference {
    /// The name of what uses.
    user: String,
    /// The name of what is used.
    used: String,
    /// Where: a path and a line.
    at: String,
}

impl Serialize for Reference {
    /// As it is said.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Display for Reference {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{} uses {} at {}", self.user, self.used, self.at)
    }
}

/// Under how many lines something that holds others found is given whole.
const LINES: u32 = 60;

/// How many characters of code an exploration gives at most: more at once is not read.
const ROOM: usize = 24_000;

/// `found`, with its code as far as there is room for it, by file; and how it hangs together.
pub(super) fn explore(index: &Index, found: &[Indexed]) -> Result<Exploration> {
    let whole: Vec<&Indexed> = found.iter().filter(|one| is_whole(one, found)).collect();
    let notes = Annotations::load(index.root(), found.iter().map(|one| one.path.as_str()))?;
    let mut budget = Budget { left: ROOM };
    let mut pieces = Vec::new();
    // What is in something given whole is given with it; the room is taken the most first.
    for one in found.iter().filter(|one| !whole.iter().any(|it| it.holds(one))) {
        let subject = Subject::new(index, one.clone());
        let code = if whole.contains(&one) { budget.take(subject.code()?) } else { Code::Members };
        pieces.push((one, piece(&subject, code, &notes)?));
    }
    Ok(Exploration::new(pieces, references(index, found)?))
}

/// Whether all of `one` is given: what is long is told by what in it was found.
fn is_whole(one: &Indexed, found: &[Indexed]) -> bool {
    one.body.count() < LINES || !found.iter().any(|other| one.holds(other))
}

/// `subject`, with what is given of its `code`.
fn piece(subject: &Subject, code: Code, notes: &Annotations) -> Result<Piece> {
    let callers = subject.callers()?;
    Ok(Piece {
        declaration: Declaration::from(subject.declaration()),
        annotations: notes.declaration(subject.declaration()),
        users: callers.certain().len(),
        maybe: callers.maybe().len(),
        code,
    })
}

/// Which of `found` uses which, and where.
fn references(index: &Index, found: &[Indexed]) -> Result<Vec<Reference>> {
    let mut all = BTreeSet::new();
    for to in found {
        let references = index.store.references().find_of(to)?;
        all.extend(references.iter().filter_map(|reference| tell(found, to, reference)));
    }
    Ok(all.into_iter().collect())
}

/// Tells `reference` of `to` by the first of `found` that is its user or holds it, and does not hold `to`.
fn tell(found: &[Indexed], to: &Indexed, reference: &store::Reference) -> Option<Reference> {
    let store::Reference { by, line, .. } = reference;
    let is_user = |from: &&Indexed| from.id == by.id || from.holds(by);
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
