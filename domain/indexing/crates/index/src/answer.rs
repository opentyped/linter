//! What a question is answered with: given as JSON, and as text.

mod callee;
mod caller;
mod code;
mod detail;
mod excerpt;
mod exploration;
mod impact;
mod link;
mod note;
mod piece;
mod place;
mod places;
mod remark;
mod split;
mod status;
mod step;
mod test;

use std::fmt::{self, Display, Formatter};

pub use callee::Callee;
pub use caller::Caller;
pub use code::Code;
pub use detail::Detail;
pub use excerpt::Excerpt;
pub use exploration::Exploration;
pub use impact::Impact;
pub use link::Link;
pub use note::Note;
pub use piece::Piece;
pub use place::Place;
pub use places::Places;
pub use remark::Remark;
use serde::Serialize;
pub use split::{Item, Split};
pub use status::Status;
pub use step::Step;
pub use test::Test;

/// What a question is answered with.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Answer {
    /// Declarations, each in one line: of `about`, `find`, `like`, `outline` and `unused`.
    Places(Places),
    /// One thing in full: of `show`.
    Detail(Box<Detail>),
    /// What a question is about, with its code: of `explore`.
    Exploration(Exploration),
    /// What uses something: of `callers`.
    Users(Split<Caller>),
    /// What something uses: of `callees`.
    Uses {
        /// Each.
        #[serde(rename = "sure")]
        callees: Vec<Callee>,
    },
    /// How far a change goes: of `impact`.
    Impact(Impact),
    /// The files with tests that a change may break: of `affected`.
    Tests(Split<Test>),
    /// The paths of files: of `files`.
    Paths(Vec<String>),
    /// All that was noted: of `notes`.
    Notes(Vec<Note>),
    /// What a note was kept on: of `note`.
    Note {
        /// Where that is.
        #[serde(rename = "noted")]
        on: String,
    },
    /// What is indexed: of `status`.
    Status(Status),
}

impl Display for Answer {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Places(places) => places.fmt(f),
            Self::Detail(detail) => detail.fmt(f),
            Self::Exploration(exploration) => exploration.fmt(f),
            Self::Users(users) => users.fmt(f),
            Self::Uses { callees } => lines(f, callees),
            Self::Impact(impact) => impact.fmt(f),
            Self::Tests(tests) => tests.fmt(f),
            Self::Paths(paths) => paths.iter().try_for_each(|path| writeln!(f, "{path}")),
            Self::Notes(notes) => lines(f, notes),
            Self::Note { on } => writeln!(f, "noted on {on}"),
            Self::Status(status) => status.fmt(f),
        }
    }
}

/// Each of `all` on a line of its own, or that there is none.
fn lines(f: &mut Formatter, all: &[impl Display]) -> fmt::Result {
    if all.is_empty() {
        return writeln!(f, "nothing");
    }
    all.iter().try_for_each(|one| writeln!(f, "{one}"))
}
