//! What `explore` answers, and its parts: the files, the pieces found in them, what is given of their code,
//! and their references to each other.

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
};

use serde::{Serialize, Serializer, ser::SerializeMap as _};
use store::declaration;

use super::{Declaration, note};

/// What a question is about, with its code, by file, and how that hangs together.
#[derive(Debug, Serialize)]
pub struct Exploration {
    /// By file, the most first.
    pub(crate) files: Vec<File>,
    /// Which of what is shown uses which: `pay uses save at bank.py:8`.
    #[serde(rename = "links")]
    pub(crate) references: Vec<Reference>,
}

impl Exploration {
    /// `pieces`, each of the declaration it is paired with, by file: the files in the order of the first piece of
    /// each, and each file's pieces as declared; and `references`.
    pub(crate) fn new(
        pieces: Vec<(&store::Declaration, Piece)>,
        references: Vec<Reference>,
    ) -> Self {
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
pub struct File {
    /// Its path.
    pub(crate) path: String,
    /// What in it, in its order.
    pub(crate) pieces: Vec<Piece>,
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "## {}", self.path)?;
        self.pieces.iter().try_for_each(|piece| piece.fmt(f))
    }
}

/// One thing that is explored.
#[derive(Debug, Serialize)]
pub struct Piece {
    /// What it is.
    #[serde(flatten)]
    pub(crate) declaration: Declaration,
    /// What was noted on it, each as it is shown with it: `ada on save: rounds down`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) notes: Vec<String>,
    /// How many are known to use it.
    pub(crate) users: usize,
    /// How many more may, by its name alone.
    pub(crate) maybe: usize,
    /// What is given of its code.
    #[serde(flatten)]
    pub(crate) code: Code,
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { declaration, users, maybe, .. } = self;
        let maybe = if *maybe > 0 { format!(", maybe {maybe} more") } else { String::new() };
        writeln!(f, "{declaration}  (used in {users} places{maybe})")?;
        note::show(f, &self.notes)?;
        self.code.fmt(f)
    }
}

/// What is given of the code of something that is explored.
#[derive(Debug)]
pub enum Code {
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
pub struct Reference {
    /// The name of what uses.
    pub(crate) user: String,
    /// The name of what is used.
    pub(crate) used: String,
    /// Where: a path and a line.
    pub(crate) at: String,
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
