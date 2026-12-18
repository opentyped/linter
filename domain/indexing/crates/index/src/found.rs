use std::collections::BTreeMap;

use serde::Serialize;
use store::{Declaration, Line, Target, Usage};

/// What was found.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Found {
    /// What was asked for, each in one line.
    Places(Vec<Place>),
    /// One thing, with what is around it.
    Shown(Box<Shown>),
    /// What a question is about.
    Explored(Explored),
    /// What uses something, or is used by it.
    Around(Around),
    /// How far a change goes.
    Reached(Reached),
    /// The files with tests of something.
    Tests(Tests),
    /// Paths.
    Files(Vec<String>),
    /// The first of what was asked for, and that there is more.
    Most {
        /// Those.
        places: Vec<Place>,
        /// How to have more.
        more: String,
    },
    /// All that was noted.
    Notes(Vec<Noted>),
    /// What was noted on.
    Noted {
        /// Where that is.
        noted: String,
    },
    /// What is indexed.
    Status(Status),
}

/// Something declared, and where.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    /// Its path and first line.
    pub at: String,
    /// It in one line.
    pub is: String,
}

/// Something that was noted.
#[derive(Debug, Serialize)]
pub struct Noted {
    /// What it is of: a path, and what in that file.
    pub of: String,
    /// Who said it.
    pub author: String,
    /// What.
    pub text: String,
    /// Whether what it is of is there no more, by that name.
    pub gone: bool,
}

/// One use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Use {
    /// Where it is written: a path and a line.
    pub at: String,
    /// What uses, or is used.
    pub what: String,
}

/// What is around something.
#[derive(Debug, Default, Serialize)]
pub struct Around {
    /// What is certain.
    pub sure: Vec<Use>,
    /// Where that name is written, and it is not known of what.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub maybe: Vec<Use>,
}

/// Something, with what is around it.
#[derive(Debug, Serialize)]
pub struct Shown {
    /// What it is.
    #[serde(flatten)]
    pub place: Place,
    /// What was noted on it.
    pub notes: Vec<String>,
    /// What uses it.
    pub used_by: Around,
    /// What it uses.
    pub uses: Vec<Use>,
    /// Its code, each line with its number; none for a file.
    pub code: String,
}

/// What a question is about.
#[derive(Debug, Serialize)]
pub struct Explored {
    /// By file, the most first.
    pub files: Vec<Excerpt>,
    /// Which of what is shown uses which.
    pub links: Vec<String>,
}

/// What is shown of a file.
#[derive(Debug, Serialize)]
pub struct Excerpt {
    /// Its path.
    pub path: String,
    /// What in it, in its order.
    pub pieces: Vec<Piece>,
}

/// One thing of it.
#[derive(Debug, Serialize)]
pub struct Piece {
    /// What it is.
    #[serde(flatten)]
    pub place: Place,
    /// What was noted on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// How many are known to use it.
    pub users: usize,
    /// How many more may, by its name alone.
    pub maybe: usize,
    /// Whether there was no room for its code.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
    /// Its code, each line with its number; nothing when it is told by what is in it, or there is no room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// How far a change goes.
#[derive(Debug, Serialize)]
pub struct Reached {
    /// What is known to use it, however far.
    pub sure: Vec<Step>,
    /// What may call it, by its name alone: what those go to is for who looks at them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub maybe: Vec<Use>,
}

/// Something a change goes to.
#[derive(Debug, Serialize)]
pub struct Step {
    /// By how many uses.
    pub depth: u32,
    /// What.
    #[serde(flatten)]
    pub place: Place,
}

/// The files with tests of something.
#[derive(Debug, Serialize)]
pub struct Tests {
    /// Those that use it.
    pub sure: Vec<String>,
    /// Those that may, by calls of a name alone.
    pub maybe: Vec<String>,
}

/// What is indexed.
#[derive(Debug, Serialize)]
pub struct Status {
    /// The directory.
    pub root: String,
    /// How many files.
    pub files: usize,
    /// How many of them are tests.
    pub tests: usize,
    /// What they are written in, and how many in each.
    pub languages: BTreeMap<String, usize>,
    /// How much is declared in them.
    pub declared: u32,
    /// Whether it is searched by what a question means, beside its words.
    pub meaning: bool,
}

impl From<&Declaration> for Place {
    fn from(one: &Declaration) -> Self {
        Self { at: one.place(), is: one.signature.clone() }
    }
}

impl Use {
    /// The one that uses what was asked for.
    pub(crate) fn by(one: &Usage) -> Self {
        Self::of(&one.by, one.line)
    }

    /// The one `by` has on `line`.
    pub(crate) fn of(by: &Declaration, line: Line) -> Self {
        Self { at: format!("{}:{line}", by.path), what: format!("{} {}", by.kind, by.name) }
    }

    /// The one that is used, when that is known.
    pub(crate) fn to(one: &Usage) -> Option<Self> {
        let at = match &one.target {
            Target::Declaration(of) => {
                return Some(Self { at: of.place(), what: format!("{} {}", of.kind, one.name) });
            }
            Target::Package(package) => format!("package {package}"),
            Target::Library(library) => format!("the language's own {library}"),
            Target::Unresolved => return None,
        };
        Some(Self { at, what: one.name.clone() })
    }
}
