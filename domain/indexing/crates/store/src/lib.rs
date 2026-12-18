//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, and notes on it. Several programs may have it open at once.
//!
//! The `Store` keeps a `Reading` of the code, and gives what was read in `code` and the `Notes` on it; `search`
//! finds what a question is about, and `database` is the file all of it is kept in.

mod code;
mod database;
mod note;
mod notes;
mod reading;
mod search;
mod store;

pub use code::{
    Declaration, Declarations, Dependent, Directory, File, Files, Line, Mention, Mentions, Reach,
    Span, Target, Usage, Usages, declaration,
};
pub use note::Note;
pub use notes::Notes;
pub use reading::Reading;
pub use search::Encoder;
pub use store::Store;
