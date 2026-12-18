//! What a question is answered with: given as JSON, and as text.

mod callee;
mod caller;
mod declaration;
mod declarations;
mod detail;
pub mod exploration;
pub mod impact;
mod note;
mod remark;
mod status;
mod suite;
mod user;
mod users;

use std::fmt::{self, Display, Formatter};

pub use callee::Callee;
pub use caller::Caller;
pub use declaration::Declaration;
pub use declarations::Declarations;
pub use detail::Detail;
pub use exploration::Exploration;
pub use impact::Impact;
pub use note::Note;
pub use remark::Remark;
use serde::Serialize;
pub use status::Status;
pub use suite::Suite;
pub use user::User;
pub use users::Users;

/// What a question is answered with.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Answer {
    /// Declarations, each in one line: of `about`, `find`, `like`, `outline` and `unused`.
    Declarations(Declarations),
    /// One thing in full: of `show`.
    Detail(Box<Detail>),
    /// What a question is about, with its code: of `explore`.
    Exploration(Exploration),
    /// What uses something: of `callers`.
    Users(Users<Caller>),
    /// What something uses: of `callees`.
    Uses {
        /// Each.
        #[serde(rename = "sure")]
        callees: Vec<Callee>,
    },
    /// How far a change goes: of `impact`.
    Impact(Impact),
    /// The files with tests that a change may break: of `affected`.
    Tests(Users<Suite>),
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
            Self::Declarations(declarations) => declarations.fmt(f),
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
